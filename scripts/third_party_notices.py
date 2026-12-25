"""Write THIRD-PARTY-NOTICES.txt: the licenses of everything built into JeaxMic.

Run after changing dependencies. Fails on a license that would forbid a
closed-source JeaxMic.
"""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAMES = ("license", "licence", "copying", "notice", "unlicense")

ORIGIN = """JeaxMic is built on parts that belong to others. Their licenses below apply to
those parts. The JeaxMic license (LICENSE) applies to everything else.

================================================================================
Base source code (MIT)
================================================================================
"""
MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""


def allowed(expression):
    """True when some choice in the SPDX expression permits a closed product."""
    choices = expression.replace("/", " OR ").replace("(", " ").replace(")", " ").split(" OR ")
    return any("GPL" not in choice for choice in choices)


def linked_packages():
    target = "x86_64-pc-windows-msvc"
    data = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target],
            cwd=ROOT,
        )
    )
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    seen, queue = set(), [data["resolve"]["root"]]
    while queue:
        node = queue.pop()
        if node in seen:
            continue
        seen.add(node)
        for dep in nodes[node]["deps"]:
            # Build and test tools are not part of the program.
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                queue.append(dep["pkg"])
    seen.discard(data["resolve"]["root"])
    return sorted((packages[i] for i in seen), key=lambda p: (p["name"], p["version"]))


def license_texts(package):
    folder = Path(package["manifest_path"]).parent
    places = [folder]
    if "git+" in package["id"]:
        places.append(folder.parent)
    files = [f for place in places for f in sorted(place.iterdir()) if f.is_file()]
    return [
        f.read_text("utf-8", "replace").strip() for f in files if f.name.lower().startswith(NAMES)
    ]


def main():
    assert allowed("MIT OR GPL-3.0") and not allowed("GPL-3.0-only")
    out = [ORIGIN + "Copyright (c) 2026 Devan Metz\n\n" + MIT]
    rule = "=" * 80
    rnnoise = (ROOT / "vendor/rnnoise/COPYING").read_text("utf-8").strip()
    out.append(f"{rule}\nRNNoise (BSD-3-Clause)\n{rule}\n{rnnoise}\n")
    texts, bare = {}, []
    for package in linked_packages():
        license = package["license"] or "see its license file"
        if not allowed(license):
            raise SystemExit(f"{package['name']} is {license}: not usable in a closed program")
        name = f"{package['name']} {package['version']} ({license})"
        found = license_texts(package)
        if not found:
            bare.append(f"{name} {package['repository'] or ''}")
        for text in found:
            texts.setdefault(text, []).append(name)
    out.append(
        f"{rule}\nRust libraries\n{rule}\n"
        "The unmodified source of every library, including those under MPL-2.0, is at\n"
        "https://crates.io/crates/<name>/<version> or the repository it names.\n"
    )
    for text, names in texts.items():
        out.append(f"{rule}\n" + "\n".join(names) + f"\n{rule}\n{text}\n")
    out.append(f"{rule}\nPublished without a license file\n{rule}\n" + "\n".join(bare) + "\n")
    (ROOT / "THIRD-PARTY-NOTICES.txt").write_text("\n".join(out), "utf-8", newline="\n")
    print(f"{len(texts)} license texts, {len(bare)} libraries without one")


if __name__ == "__main__":
    main()
