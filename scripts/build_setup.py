"""Build a release into dist/: the setup file and the signed update for JeaxMic's own updater.

Needs Inno Setup 6.7 or later and the signing key in ~/.jeaxmic/signing-key. The key is the
only thing that lets installed copies trust an update: keep a backup, never share it.
Publishing jeaxtech.org afterwards puts the update button in every installed JeaxMic.
"""

import hashlib
import os
import re
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

from verify_release import updater_key

ROOT = Path(__file__).resolve().parent.parent
CABLE = "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip"
CABLE_SHA256 = "bc44e8974191a5a2427d6c979e2dab08dbb09925f3f435dfa2f0ba3e45b6eb90"


def compiler():
    found = shutil.which("ISCC")
    folders = ("LOCALAPPDATA", r"Programs"), ("ProgramFiles(x86)", ""), ("ProgramFiles", "")
    for variable, inside in folders:
        path = Path(os.environ.get(variable, "")) / inside / "Inno Setup 6" / "ISCC.exe"
        found = found or (path.is_file() and path)
    if not found:
        raise SystemExit("Install Inno Setup first: winget install JRSoftware.InnoSetup")
    return found


def fetch_cable():
    """VB-Audio's own driver package, exactly the one that was reviewed."""
    pack = ROOT / "target/vbcable.zip"
    if not pack.is_file():
        pack.parent.mkdir(exist_ok=True)
        with urllib.request.urlopen(CABLE, timeout=60) as reply:
            pack.write_bytes(reply.read())
    if hashlib.sha256(pack.read_bytes()).hexdigest() != CABLE_SHA256:
        pack.unlink()
        raise SystemExit("VB-CABLE's package changed. Review it, then update its hash.")
    folder = ROOT / "target/vbcable"
    shutil.rmtree(folder, ignore_errors=True)
    with zipfile.ZipFile(pack) as archive:
        archive.extractall(folder)


def sign(built, package):
    shutil.copy2(built, package)
    key = (Path.home() / ".jeaxmic/signing-key").read_text("ascii")
    script = [sys.executable, str(ROOT / "scripts/sign_release.py"), str(package)]
    subprocess.run(script, env=os.environ | {"JEAXMIC_SIGNING_KEY": key}, check=True)
    digest = hashlib.sha256(package.read_bytes()).hexdigest()
    Path(f"{package}.sha256").write_text(f"{digest}  {package.name}\n", "ascii", newline="\n")
    # An update that installed copies would refuse must fail here instead.
    signature = bytes.fromhex(Path(f"{package}.sig").read_text("ascii").strip())
    message = f"jeaxmic-release-v1\n{package.name}\n{digest}\n".encode()
    updater_key().verify(signature, message)


def main():
    version = re.search(r'^version = "(.+?)"', (ROOT / "Cargo.toml").read_text("utf-8"), re.M)[1]
    subprocess.run(["cargo", "build", "--locked", "--release"], cwd=ROOT, check=True)
    fetch_cable()
    subprocess.run(
        [compiler(), "/Qp", f"/DVersion={version}", str(ROOT / "installer/jeaxmic.iss")], check=True
    )
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    for old in dist.glob("*JeaxMic*"):  # also matches jeaxmic-v… on Windows
        old.unlink()
    shutil.copy2(ROOT / f"target/setup/JeaxMic-Setup-{version}.exe", dist / "JeaxMic-Setup.exe")
    sign(ROOT / "target/release/jeaxmic.exe", dist / f"jeaxmic-v{version}-windows-x64.exe")
    print(*sorted(dist.iterdir()), sep="\n")


if __name__ == "__main__":
    main()
