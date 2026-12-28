"""Un essai avec une vraie IA : elle ne travaille que par ce script, qui compte ce qu'elle lit.

    python3 essai.py lancer <essai> '<commande>'      ce que l'IA lance, dans le projet
    python3 essai.py compter <campagne> <essai>...    commandes, étapes et texte lu, depuis les fichiers gardés

Le dossier du projet se donne par la variable PROJET, celui de la campagne par CAMPAGNE.
Chaque commande est notée dans `commandes/<essai>.jsonl`. Une sortie est coupée à 29 000 caractères.

Le texte lu est une estimation : caractères affichés divisés par 3,6. À chaque étape, une IA relit toute la
conversation : on additionne donc ce qu'elle a sous les yeux à chaque étape, règles du projet comprises.
Ce n'est ni un compteur de fournisseur, ni une facture.

Lance l'IA dans un compte ou une machine sans rien d'autre : ce script n'isole pas le projet du reste du disque.
"""
import json, os, pathlib, re, subprocess, sys, time

COUPE = 29_000
CARACTERES_PAR_TOKEN = 3.6


def lancer(essai, commande):
    debut = time.time()
    fini = subprocess.run(["bash", "-c", commande], cwd=os.environ["PROJET"], text=True, timeout=200,
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    entier = fini.stdout.rstrip("\n")
    sortie = entier if len(entier) <= COUPE else f"{entier[:COUPE]}\n[sortie coupée : {COUPE} caractères sur {len(entier)}]"
    ligne = {"t": debut, "duree": time.time() - debut, "cmd": commande, "car": len(sortie), "entier": len(entier)}
    dossier = pathlib.Path(os.environ["CAMPAGNE"]) / "commandes"
    dossier.mkdir(exist_ok=True)
    with open(dossier / f"{essai}.jsonl", "a", encoding="utf-8") as journal:
        journal.write(json.dumps(ligne, ensure_ascii=False) + "\n")
    print(sortie)
    return fini.returncode


def compter(campagne, essai):
    consigne = (campagne / "consignes" / f"{essai}.txt").read_text("utf-8")
    regles = re.search(r"<regles>\n(.*?)</regles>", consigne, re.S).group(1).strip()
    journal = (campagne / "commandes" / f"{essai}.jsonl").read_text("utf-8").splitlines()
    commandes = sorted(map(json.loads, journal), key=lambda c: c["t"])
    etapes, fin = [], 0
    for c in commandes:
        # Même étape : lancée avant la fin des précédentes, ou moins d'une seconde et demie après la dernière.
        if etapes and (c["t"] - etapes[-1][-1]["t"] < 1.5 or c["t"] < fin):
            etapes[-1].append(c)
        else:
            etapes.append([c])
        fin = max(fin, c["t"] + c["duree"])
    lu = cumul = len(regles) / CARACTERES_PAR_TOKEN
    for etape in etapes:
        lu += sum(c["car"] for c in etape) / CARACTERES_PAR_TOKEN
        cumul += lu
    return len(commandes), len(etapes), round(cumul)


if __name__ == "__main__":
    if sys.argv[1] == "lancer":
        sys.exit(lancer(sys.argv[2], sys.argv[3]))
    print("essai,tokens,commandes,etapes")
    for essai in sys.argv[3:]:
        commandes, etapes, tokens = compter(pathlib.Path(sys.argv[2]), essai)
        print(essai, tokens, commandes, etapes, sep=",")
