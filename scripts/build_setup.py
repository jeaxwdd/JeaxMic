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
from pathlib import Path

from verify_release import updater_key

ROOT = Path(__file__).resolve().parent.parent


def compiler():
    found = shutil.which("ISCC")
    folders = ("LOCALAPPDATA", r"Programs"), ("ProgramFiles(x86)", ""), ("ProgramFiles", "")
    for variable, inside in folders:
        path = Path(os.environ.get(variable, "")) / inside / "Inno Setup 6" / "ISCC.exe"
        found = found or (path.is_file() and path)
    if not found:
        raise SystemExit("Install Inno Setup first: winget install JRSoftware.InnoSetup")
    return found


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
