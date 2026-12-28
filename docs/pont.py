"""À placer dans outils/. Écrit pont/, les pages que lit l’arbre mère. « --verifier » : code 1 si elles ne sont plus à jour. À copier librement (CC0)."""
import json, pathlib, sys, tomllib

racine = pathlib.Path(__file__).resolve().parent.parent
SENS = {"en vigueur": "valide", "à décider": "ouvert", "abandonné": "refuse"}  # tes mots, puis les sens communs
en_tete = lambda x: json.dumps(x, ensure_ascii=False)

pages = {}
for f in sorted(racine.glob("fiches/*.toml")):
    source = f.read_text(encoding="utf-8")
    x, nom = tomllib.loads(source), f.relative_to(racine).as_posix()
    champs = {
        "type": x.get("type", "decision"),
        "resume": x["titre"],
        "statut": "remplace" if "remplacee_par" in x else SENS[x["etat"]] if "etat" in x else "",
        "maj": x["date"],
        "sujets": x.get("sujets", []),
        "preuves": [f"{nom} :: {ligne.strip()}" for ligne in source.splitlines() if ligne.strip()] + x.get("preuves", []),
        "depend_de": [f"[[{y}]]" for y in x.get("depend_de", [])],
        "decide_par": x.get("decide_par", ""),
    }
    champs["remplacee_par"] = x.get("remplacee_par", "")
    lignes = ["---", *(f"{c}: {en_tete(v)}" for c, v in champs.items() if v), "---", f"# {x['titre']}", "", x["texte"], "", f"Page calculée depuis `{nom}`."]
    pages[racine / "pont" / f"{f.stem}.md"] = "\n".join(lignes) + "\n"

presentes = {p: p.read_text(encoding="utf-8") for p in (racine / "pont").glob("*.md")}
if "--verifier" in sys.argv:
    print("pont/ est à jour" if presentes == pages else "pont/ n'est plus à jour : lance python3 outils/pont.py")
    sys.exit(presentes != pages)
(racine / "pont").mkdir(exist_ok=True)
for p in presentes.keys() - pages.keys():
    p.unlink()
for p, texte in pages.items():
    p.write_text(texte, encoding="utf-8", newline="\n")
print(f"pont/ : {len(pages)} pages")
