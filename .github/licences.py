"""Écrit LICENCES-TIERCES.txt : les licences des bibliothèques comprises dans les programmes publiés.

À relancer après un changement de dépendance : python3 .github/licences.py
"""
import json
import pathlib
import subprocess

CIBLES = ["x86_64-unknown-linux-musl", "aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-pc-windows-msvc"]
MUSL = """Copyright © 2005-2020 Rich Felker, et al.

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def comprises(cible):
    """Les paquets liés au programme pour ce système, sans les outils de compilation."""
    m = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", cible]))
    noeuds = {n["id"]: n for n in m["resolve"]["nodes"]}
    paquets = {p["id"]: p for p in m["packages"]}
    racine, vus = m["resolve"]["root"], {}
    reste = [racine]
    while reste:
        i = reste.pop()
        if i in vus or any("proc-macro" in c["kind"] for c in paquets[i]["targets"]):
            continue
        vus[i] = paquets[i]
        reste += [d["pkg"] for d in noeuds[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    del vus[racine]
    return vus


paquets = {}
for cible in CIBLES:
    paquets |= comprises(cible)
textes = {}
for p in sorted(paquets.values(), key=lambda p: (p["name"], p["version"])):
    fichiers = [f for f in sorted(pathlib.Path(p["manifest_path"]).parent.iterdir()) if f.name.lower().startswith(("licen", "copying"))]
    # Au choix entre MIT et Apache 2.0 : le texte MIT, qui porte le nom des auteurs.
    choisis = [f for f in fichiers if "mit" in f.name.lower()] or fichiers
    choisis += sorted(pathlib.Path(p["manifest_path"]).parent.glob("src/**/LICENSE-UNICODE"))
    assert choisis, f"{p['name']} : licence introuvable"
    for f in choisis:
        textes.setdefault(f.read_text(encoding="utf-8").replace("\r\n", "\n").strip(), []).append(f"{p['name']} {p['version']} ({p['license']})")

parts = ["Les programmes publiés comprennent ces bibliothèques, la bibliothèque standard de Rust (MIT OR Apache-2.0,\n"
         "https://github.com/rust-lang/rust) et, sous Linux, musl. Leurs licences restent celles de leurs auteurs."]
parts += ["\n".join(noms) + "\n\n" + texte for texte, noms in textes.items()] + ["musl (MIT)\n\n" + MUSL]
pathlib.Path("LICENCES-TIERCES.txt").write_text(("\n\n" + "-" * 80 + "\n\n").join(parts) + "\n", encoding="utf-8", newline="\n")
