"""Recherche sans IA : la bonne page arrive-t-elle en premier ?

Corpus : les pages de documentation web de MDN qui existent en français et en anglais.
    git clone https://github.com/mdn/content                 (commit db8bd6d72258)
    git clone https://github.com/mdn/translated-content      (commit c90619247468)
    python3 recherche.py <dossier des deux copies> <programme memoire> > resultats.csv

Trois recherches reçoivent les mêmes mots :
- memoire : `memoire chercher`, réglages d'origine ;
- bm25    : le classement standard des moteurs de recherche, par SQLite FTS5, titre compté 5 fois ;
- grep    : les pages qui contiennent le plus de mots de la question, puis le plus d'occurrences.
« a ou b » vaut « l'un des deux mots » pour les trois.
Python 3.11 ou plus, sans rien installer.
"""
import csv, html, json, pathlib, re, sqlite3, subprocess, sys, tempfile, unicodedata
from concurrent.futures import ThreadPoolExecutor

ICI = pathlib.Path(__file__).parent
VIDES = set("le la les l un une des de du d a au aux en sur par ou et entre the an of from in on or and between to over".split())


def simple(texte):
    sans = unicodedata.normalize("NFD", texte.lower())
    return "".join(c for c in sans if unicodedata.category(c) != "Mn")


def corpus(source, sortie):
    racines = {"fr": source / "translated-content/files/fr/web", "en": source / "content/files/en-us/web"}
    pages = {l: {str(f.parent.relative_to(r)): f for f in r.rglob("index.md")} for l, r in racines.items()}
    communes = sorted(set(pages["fr"]) & set(pages["en"]))
    tout = {"fr": [], "en": []}
    for langue in tout:
        for nom in communes:
            brut = html.unescape(pages[langue][nom].read_text("utf-8"))
            trouve = re.search(r"^title: *(.+)$", brut, re.M)
            titre = trouve.group(1).strip("\"' ").replace('"', "'")
            corps = re.sub(r"\A---\n.*?\n---\n", "", brut, flags=re.S)
            corps = re.sub(r"\{\{ *\w+\([\"']([^\"']+)[\"'].*?\)\}\}", r"\1", corps)
            corps = re.sub(r"\{\{.*?\}\}", "", corps)
            fichier = sortie / langue / (nom + ".md")
            fichier.parent.mkdir(parents=True, exist_ok=True)
            fichier.write_text(f'---\ntitre: "{titre}"\n---\n{corps}', "utf-8")
            tout[langue].append((nom, titre, corps))
        (sortie / langue / "memoire.toml").write_text(f'[projet]\nnom = "mdn"\nlangue = "{langue}"\n', "utf-8")
    return tout


def groupes(question):
    """« police ou font téléchargée » donne [[police, font], [telechargee]]."""
    mots = re.findall(r"\w+", simple(question))
    sortie, i = [], 0
    while i < len(mots):
        if mots[i] in ("ou", "or") and sortie and i + 1 < len(mots):
            sortie[-1].append(mots[i + 1])
            i += 1
        elif mots[i] not in VIDES:
            sortie.append([mots[i]])
        i += 1
    return sortie


def par_grep(pages, question):
    G, notes = groupes(question), []
    for nom, texte in pages:
        compte = [sum(texte.count(m) for m in g) for g in G]
        if any(compte):
            notes.append((-sum(c > 0 for c in compte), -sum(compte), nom))
    return [n[2] for n in sorted(notes)[:6]]


def par_bm25(base, question):
    voulu = " OR ".join(f'"{m}"' for g in groupes(question) for m in g)
    return [r[0] for r in base.execute("SELECT nom FROM p WHERE p MATCH ? ORDER BY bm25(p, 0, 5, 1) LIMIT 6", (voulu,))]


def par_memoire(programme, dossier, question):
    sortie = subprocess.run(
        [programme, "--racine", str(dossier), "chercher", *question.split(), "--json", "--max", "6"],
        capture_output=True, text=True, stdin=subprocess.DEVNULL, check=True)
    return [r["chemin"][:-3] for r in next(iter(json.loads(sortie.stdout).values()))["resultats"]]


def main():
    source, programme = pathlib.Path(sys.argv[1]), sys.argv[2]
    questions = list(csv.DictReader(open(ICI / "questions.csv", encoding="utf-8")))
    ecrire = csv.writer(sys.stdout, lineterminator="\n")
    ecrire.writerow(["methode", "langue", "groupe", "lot", "question", "rang", "trouve"])
    with tempfile.TemporaryDirectory() as t:
        sortie = pathlib.Path(t)
        tout = corpus(source, sortie)
        print(f"{len(tout['fr'])} pages par langue", file=sys.stderr)
        for langue, pages in tout.items():
            base = sqlite3.connect(":memory:")
            decoupe = "porter unicode61 remove_diacritics 2" if langue == "en" else "unicode61 remove_diacritics 2"
            base.execute(f"CREATE VIRTUAL TABLE p USING fts5(nom UNINDEXED, titre, corps, tokenize='{decoupe}')")
            base.executemany("INSERT INTO p VALUES (?,?,?)", pages)
            plat = [(n, simple(ti + "\n" + c)) for n, ti, c in pages]
            texte = [q[langue] for q in questions]
            with ThreadPoolExecutor(4) as fils:
                m = list(fils.map(lambda q: par_memoire(programme, sortie / langue, q), texte))
            resultats = {"memoire": m, "bm25": [par_bm25(base, q) for q in texte], "grep": [par_grep(plat, q) for q in texte]}
            for methode, listes in resultats.items():
                for q, liste in zip(questions, listes):
                    voulues = q["pages"].split("|")
                    fins = [x.split("/")[-1].lower() for x in liste]
                    rang = next((i + 1 for i, x in enumerate(fins) if x in voulues), 0)
                    ecrire.writerow([methode, langue, q["groupe"], q["lot"], q[langue], rang, " ".join(liste)])


main()
