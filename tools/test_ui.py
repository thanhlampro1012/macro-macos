"""Run the local UI fixture in an isolated Chrome profile on Windows or macOS."""
from pathlib import Path
import re
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
subprocess.run([sys.executable, "tools/preview.py"], cwd=root, check=True)
page = root / "build/preview/test.html"
browser = ("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" if sys.platform == "darwin"
           else r"C:\Program Files\Google\Chrome\Application\chrome.exe")
cmd = [browser, "--headless", "--disable-gpu", "--no-first-run", "--disable-background-networking",
       "--disable-extensions", "--no-default-browser-check", f"--user-data-dir={page.parent/'qa-isolated'}"]
for size in ("1030,720", "680,500", "390,844"):
    options = ["--force-dark-mode"] if size == "680,500" else []
    result = subprocess.run(cmd + options + [f"--window-size={size}", "--dump-dom", page.as_uri()],
                            capture_output=True, timeout=40, check=True)
    status = re.search(rb'data-qa="([^"]+)"', result.stdout)
    if not status or status[1] != b"passed-39":
        raise SystemExit(f"{size}: {status[1] if status else 'no test result'}")
    print(size, status[1].decode())
