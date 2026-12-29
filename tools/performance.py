"""Run on an unlocked Mac. Default long test is one continuous 24-hour process."""
import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "dist/MacroMacOS.app/Contents/MacOS/MacroMacOS"

def measure(seconds):
    metrics = ROOT / "build/metrics"
    metrics.mkdir(parents=True, exist_ok=True)
    samples, cpu, memory = [], [], []
    def collect():
        for line in proc.stdout:
            if line.startswith("PROBE_US "):
                samples.append(int(line.split()[1]) / 1000)
    with subprocess.Popen([APP, "--benchmark"], stdout=subprocess.PIPE, text=True) as proc:
        listener = threading.Thread(target=collect, daemon=True)
        listener.start()
        try:
            deadline = time.monotonic()+40
            while not samples:
                if proc.poll() is not None or time.monotonic()>deadline:
                    raise RuntimeError("App exited or no Carbon/WebKit acknowledgement within 40 s")
                time.sleep(.1)
            start = time.monotonic()
            last_count = len(samples)
            last_ack = start
            with (metrics / "samples.csv").open("w", encoding="utf8") as log:
                print("elapsed_s,host_cpu_pct,host_rss_mib,probe_count,last_latency_ms",file=log)
                while time.monotonic()-start < seconds:
                    time.sleep(min(5, max(.01,seconds-(time.monotonic()-start))))
                    if proc.poll() is not None:
                        raise RuntimeError("App exited during benchmark")
                    values = subprocess.check_output(["/bin/ps","-p",str(proc.pid),"-o","%cpu=,rss="],
                        text=True,env={**os.environ,"LC_ALL":"C"}).split()
                    cpu.append(float(values[0]))
                    memory.append(int(values[1])/1024)
                    if len(samples)!=last_count:
                        last_count,last_ack=len(samples),time.monotonic()
                    if time.monotonic()-last_ack>30:
                        raise RuntimeError("UI unresponsive for more than 30 seconds")
                    print(round(time.monotonic()-start,1),cpu[-1],round(memory[-1],2),
                          len(samples),samples[-1],sep=",",file=log,flush=True)
            elapsed=time.monotonic()-start
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
            listener.join(timeout=2)
    if len(samples)<2:
        raise RuntimeError("Insufficient acknowledgements")
    summary = dict(arch=platform.machine(),os=platform.mac_ver()[0],seconds=round(elapsed,1),
                   samples=len(samples),host_cpu_mean_pct=round(statistics.mean(cpu),2),
                   host_peak_rss_mib=round(max(memory),2),p50_ms=round(statistics.median(samples),3),
                   p95_ms=round(statistics.quantiles(samples,n=100,method="inclusive")[94],3))
    output=json.dumps(summary,indent=2)
    print(output)
    (metrics/"summary.json").write_text(output+"\n",encoding="utf8")
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"],"a",encoding="utf8") as md:
            print("### App host only · Carbon → WebKit → native\n\n```json\n"+output+"\n```",file=md)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--seconds",type=int,default=86400)
    args=parser.parse_args()
    if platform.system()!="Darwin" or args.seconds<10:
        parser.error("Use a Mac and a duration of at least 10 seconds")
    measure(args.seconds)
