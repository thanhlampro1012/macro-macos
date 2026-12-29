"""Build with the system SDK on macOS or Rust's Darwin linker on Windows."""
import hashlib
import os
from pathlib import Path
import plistlib
import struct
import subprocess
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "build"
DIST = ROOT / "dist"
NAME = "MacroMacOS"
ARCHS = {"x86_64": 0x01000007, "aarch64": 0x0100000C}
LIBS = {
    "AppKit": ("C", "_OBJC_CLASS_$_NSApplication"),
    "WebKit": ("A", "_OBJC_CLASS_$_WKWebView"),
    "ServiceManagement": ("A", "_OBJC_CLASS_$_SMAppService"),
    "Carbon": ("A", "_GetEventDispatcherTarget _InstallEventHandler _GetEventParameter _RegisterEventHotKey _UnregisterEventHotKey _CreateEvent _SetEventParameter _SendEventToEventTarget _ReleaseEvent _GetEventKind")
}


def link_interfaces():
    """Minimal text-based import tables for Windows cross builds only."""
    sdk = BUILD / "interfaces"
    def stub(path, install, symbols):
        dest = sdk / path
        dest.parent.mkdir(exist_ok=True, parents=True)
        exports = ", ".join("'" + s + "'" for s in symbols.split())
        dest.write_text(f"""--- !tapi-tbd
tbd-version: 4
targets: [ arm64-macos, x86_64-macos ]
install-name: '{install}'
exports:
  - targets: [ arm64-macos, x86_64-macos ]
    symbols: [ {exports} ]
...
""", encoding="ascii")

    symbols = (ROOT / "tools/system-symbols.txt").read_text(encoding="ascii")
    for name in ("System", "c", "m"):
        stub(f"usr/lib/lib{name}.tbd", "/usr/lib/libSystem.B.dylib", symbols)
    stub("usr/lib/libobjc.tbd", "/usr/lib/libobjc.A.dylib",
         "_objc_msgSend _objc_getClass _objc_allocateClassPair _objc_registerClassPair "
         "_class_addMethod _sel_registerName _objc_autoreleasePoolPush _objc_autoreleasePoolPop")
    for name, (version, symbols) in LIBS.items():
        folder = f"System/Library/Frameworks/{name}.framework"
        stub(f"{folder}/{name}.tbd", f"/{folder}/Versions/{version}/{name}", symbols)
    return str(sdk)


def inspect(data, cpu):
    magic, arch, subtype, filetype, count = struct.unpack_from("<5I", data)
    assert (magic, arch, filetype) == (0xFEEDFACF, cpu, 2)
    commands, libraries = {}, set()
    offset = 32
    for _ in range(count):
        kind, size = struct.unpack_from("<II", data, offset)
        commands[kind] = offset
        if kind == 12:  # LC_LOAD_DYLIB
            name = offset + struct.unpack_from("<I", data, offset+8)[0]
            libraries.add(data[name:data.index(b"\0", name)].decode().split("/")[-1])
        offset += size
    assert set(LIBS) | {"libSystem.B.dylib","libobjc.A.dylib"} <= libraries, libraries
    assert 0x80000028 in commands  # LC_MAIN
    syms, count = struct.unpack_from("<II", data, commands[2]+8)
    for i in range(count):
        _, kind, _, desc = struct.unpack_from("<IBBH", data, syms+16*i)
        if kind == 1:
            assert desc >> 8 != 254, "Unexpected flat namespace import"
    if sys.platform != "darwin":
        # Check the ad hoc signature made by LLD, including each page hash.
        start, length = struct.unpack_from("<II", data, commands[0x1D]+8)
        assert start+length <= len(data)
        assert struct.unpack_from(">I", data, start)[0] == 0xFADE0CC0
        cd = start + struct.unpack_from(">I", data, start+16)[0]
        assert struct.unpack_from(">I", data, cd)[0] == 0xFADE0C02
        hashes, _, _, pages, limit = struct.unpack_from(">5I", data, cd+16)
        assert limit == start and data[cd+36:cd+38] == bytes([32,2])
        chunk = 1 << data[cd+39]
        for page in range(pages):
            digest = hashlib.sha256(data[page*chunk:min((page+1)*chunk,limit)]).digest()
            pos = cd+hashes+32*page
            assert data[pos:pos+32] == digest
    return subtype


def build():
    env = dict(os.environ, MACOSX_DEPLOYMENT_TARGET="13.0")
    if sys.platform != "darwin":
        env["SDKROOT"] = link_interfaces()
        env["RUSTFLAGS"] = "-Clinker=rust-lld -Clinker-flavor=ld64.lld -Clink-arg=-adhoc_codesign"
    fat = bytearray(struct.pack(">II", 0xCAFEBABE, len(ARCHS)) + bytes(20*len(ARCHS)))
    for i, (arch,cpu) in enumerate(ARCHS.items()):
        target = arch + "-apple-darwin"
        subprocess.run(["cargo","build","--release","--locked","--target",target],env=env,check=True)
        part = (ROOT / "target" / target / "release/macro-macos").read_bytes()
        subtype = inspect(part,cpu)
        fat.extend(bytes(-len(fat) % 16384))
        struct.pack_into(">5I", fat, 8+20*i, cpu,subtype,len(fat),len(part),14)
        fat.extend(part)
        print(arch, "verified,", len(part), "bytes")
    return fat


def package():
    os.chdir(ROOT)
    BUILD.mkdir(exist_ok=True)
    DIST.mkdir(exist_ok=True)
    app = DIST / (NAME+".app")
    contents = app / "Contents"
    executable = contents / "MacOS" / NAME
    executable.parent.mkdir(exist_ok=True,parents=True)
    executable.write_bytes(build())
    executable.chmod(0o755)
    info = dict(CFBundleName="Macro macOS",CFBundleDisplayName="Macro macOS",
                CFBundleExecutable=NAME,CFBundleIdentifier="local.phimnhanh.mac",
                CFBundlePackageType="APPL",CFBundleInfoDictionaryVersion="6.0",
                CFBundleShortVersionString="1.1.0",CFBundleVersion="2",
                LSMinimumSystemVersion="13.0",NSHighResolutionCapable=True,
                NSPrincipalClass="NSApplication",CFBundleDevelopmentRegion="vi",
                LSApplicationCategoryType="public.app-category.productivity")
    icon = ROOT / "ui/AppIcon.icns"
    if icon.is_file():
        (contents / "Resources").mkdir(exist_ok=True)
        (contents / "Resources" / icon.name).write_bytes(icon.read_bytes())
        info["CFBundleIconFile"] = icon.name
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    if sys.platform == "darwin":
        subprocess.run(["codesign","--force","--sign","-",app],check=True)
        subprocess.run(["codesign","--verify","--strict",app],check=True)
    archive = DIST / (NAME+"-macOS-Universal.zip")
    with ZipFile(archive,"w") as out:
        for path in app.rglob("*"):
            if path.is_file():
                entry = ZipInfo(path.relative_to(DIST).as_posix())
                entry.create_system = 3
                entry.external_attr = (0o100755 if path == executable else 0o100644) << 16
                out.writestr(entry,path.read_bytes(),compress_type=ZIP_DEFLATED)
    with ZipFile(archive) as check:
        assert check.testzip() is None
        exe = check.getinfo(executable.relative_to(DIST).as_posix())
        assert (exe.external_attr >> 16) & 0o111 == 0o111
        data = check.read(exe)
        assert struct.unpack_from(">II",data) == (0xCAFEBABE,2)
        for i in range(2):
            cpu,_,offset,size,align = struct.unpack_from(">5I",data,8+i*20)
            assert offset % (1 << align) == 0
            inspect(data[offset:offset+size],cpu)
    print(archive, archive.stat().st_size, "bytes")


if __name__ == "__main__":
    package()
