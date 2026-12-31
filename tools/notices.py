"""Collect the licenses of all libraries in the app: python3 tools/notices.py Drittlizenzen.txt"""

import json
from pathlib import Path
import re
import subprocess
import sys

meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", "aarch64-apple-darwin"],
    cwd=Path(__file__).resolve().parents[1]))
packages = {p["id"]: p for p in meta["packages"]}
nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
root = meta["resolve"]["root"]
# Ordinary dependencies end up in the program, build scripts and tests do not.
todo, used = [root], set()
while todo:
    i = todo.pop()
    if i not in used:
        used.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
libraries = sorted((packages[i] for i in used - {root}), key=lambda p: (p["name"], p["version"]))

texts, bare = {}, []
for p in libraries:
    if not (p["license"] or p["license_file"]):
        raise SystemExit(f"{p['name']} names no license.")
    files = [f for f in sorted(Path(p["manifest_path"]).parent.iterdir())
             if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|notice|unlicense)", f.name)]
    for f in files:
        text = f.read_text(errors="replace").strip()
        texts.setdefault(" ".join(text.split()), (text, []))[1].append(f"{p['name']} {p['version']}")
    if not files:
        bare.append(p)

out = ["""„Leonie & Ina“ enthält die folgenden Open-Source-Bibliotheken. Ihre Lizenztexte stehen darunter.

Die Stimmen entstanden mit dem Sprachmodell Qwen3-TTS (Apache 2.0), die Musik mit ACE-Step 1.5 (MIT). Beide
Modelle sind nicht Teil des Spiels. Die Schrift kommt von macOS und liegt der App nicht bei.
DualSense und PlayStation sind Marken von Sony Interactive Entertainment. Das Spiel ist kein Produkt von Sony.
"""]
out += [f"{p['name']} {p['version']}: {p['license']}, {p['repository'] or 'https://crates.io/crates/' + p['name']}"
        for p in libraries]
out.append("\nDiese Bibliotheken nennen ihre Lizenz, liefern aber keinen eigenen Text mit. "
           "Die allgemeinen Texte stehen unten:\n")
out += [f"{p['name']} {p['version']}: {p['license']}, {', '.join(p['authors']) or 'its contributors'}" for p in bare]
for text, names in sorted(texts.values(), key=lambda t: -len(t[1])):
    out.append(f"\n{'=' * 100}\n{', '.join(names)}\n{'=' * 100}\n\n{text}")
Path(sys.argv[1]).write_text("\n".join(out) + "\n")
print(f"{len(libraries)} Bibliotheken, {len(texts)} Lizenztexte, {len(bare)} ohne eigenen Text")
