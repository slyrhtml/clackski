#!/usr/bin/env python3
"""Writes THIRD-PARTY-LICENSES.txt for the Rust libraries built into the app.

Run from the repo root after changing dependencies.
"""
import json
import pathlib
import subprocess

meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked",
     "--filter-platform", "aarch64-apple-darwin"]))
nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}

# Follow only normal dependencies: build and test tools are not shipped.
used, todo = set(), [meta["resolve"]["root"]]
while todo:
    current = todo.pop()
    if current not in used:
        used.add(current)
        todo += [d["pkg"] for d in nodes[current]["deps"]
                 if any(k["kind"] is None for k in d["dep_kinds"])]
used.discard(meta["resolve"]["root"])

packages = sorted((p for p in meta["packages"] if p["id"] in used),
                  key=lambda p: (p["name"], p["version"]))
texts = {}
lines = ["Rust libraries built into Clackski", ""]
for p in packages:
    name = f'{p["name"]} {p["version"]}'
    lines.append(f'{name} | {p["license"]} | https://crates.io/crates/{p["name"]}/{p["version"]}')
    folder = pathlib.Path(p["manifest_path"]).parent
    for file in sorted(folder.iterdir()):
        if file.is_file() and file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")):
            texts.setdefault(file.read_text(errors="replace").strip(), []).append(name)

lines += ["", "Source code for every library, including those under the MPL, is at the",
          "address listed beside it.", ""]
for text, names in texts.items():
    lines += ["=" * 78, "Applies to: " + ", ".join(names), "=" * 78, "", text, ""]
pathlib.Path("THIRD-PARTY-LICENSES.txt").write_text("\n".join(lines))
print(f"{len(packages)} libraries, {len(texts)} license texts")
