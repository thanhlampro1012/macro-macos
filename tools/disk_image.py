"""Assemble an ad hoc test DMG, or sign and notarize with the operator's Mac keychain."""
import argparse
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]

def call(*args):
    subprocess.run(args,check=True)

def create(identity,profile):
    source = ROOT / "dist/MacroMacOS.app"
    if not source.is_dir():
        raise SystemExit("Run tools/package.py first.")
    work = Path(tempfile.mkdtemp(prefix="dmg-",dir=ROOT/"build"))
    stage = work / "payload"
    stage.mkdir()
    app = stage / source.name
    call("ditto",source,app)
    (stage / "Applications").symlink_to("/Applications",target_is_directory=True)
    if identity:
        call("codesign","--force","--sign",identity,"--options","runtime","--timestamp",app)
    call("codesign","--verify","--strict","--verbose=2",app)
    dmg = work / ("MacroMacOS-notarized.dmg" if profile else "MacroMacOS.dmg")
    call("hdiutil","create","-volname","Macro macOS","-srcfolder",stage,"-format","UDZO",dmg)
    if profile:
        call("codesign","--force","--sign",identity,"--timestamp",dmg)
        call("codesign","--verify","--verbose=2",dmg)
        call("xcrun","notarytool","submit",dmg,"--keychain-profile",profile,"--wait")
        call("xcrun","stapler","staple",dmg)
        call("xcrun","stapler","validate",dmg)
        call("spctl","--assess","--type","open","--context","context:primary-signature",dmg)
    call("hdiutil","verify",dmg)
    out = ROOT / "dist" / dmg.name
    dmg.replace(out)
    print(out)

if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--identity",help="Developer ID Application identity installed in Keychain")
    parser.add_argument("--keychain-profile",help="Submit DMG to Apple using this stored notarytool profile")
    options=parser.parse_args()
    if bool(options.identity)!=bool(options.keychain_profile):
        parser.error("Provide both identity and keychain profile, or neither for local testing.")
    if sys.platform!="darwin":
        parser.error("macOS required.")
    create(options.identity,options.keychain_profile)
