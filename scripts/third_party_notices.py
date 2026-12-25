"""Write THIRD-PARTY-NOTICES.txt: the licenses of everything built into JeaxMic.

Run after changing dependencies. Fails on a license that would forbid a
closed-source JeaxMic.
"""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAMES = ("license", "licence", "copying", "notice", "unlicense")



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
    rule = "=" * 80
    # The introduction and the base code's MIT notice stay as the file has them:
    # that license lets JeaxMic be closed only while its notice is kept.
    kept = (ROOT / "THIRD-PARTY-NOTICES.txt").read_text("utf-8").split(f"{rule}\nRNNoise")[0]
    assert "Base source code (MIT)" in kept and "Permission is hereby granted" in kept
    out = [kept.rstrip() + "\n"]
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
