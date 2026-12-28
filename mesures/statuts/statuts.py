"""Décisions abandonnées de sept dépôts publics : l'outil les reconnaît-il, sans aucun réglage ?

    python3 statuts.py <programme memoire> <dossier de travail vide> > resultats.csv

Copie chaque dépôt au commit indiqué, y lance `memoire installer`, puis demande le statut de chaque décision.
`corrige.csv` est écrit à la main, en lisant le début et la partie « Status » de chaque décision : remplacée, obsolète,
abandonnée ou refusée. Deux textes qui ne tranchent pas y sont notés « ambigu » et ne comptent pas. adr013 de Backstage
manquait au corrigé et a été ajouté après le premier passage : son texte dit bien « superseded ».
Rien n'est envoyé à ces dépôts. Python 3.11 ou plus et git.
"""
import csv, json, pathlib, subprocess, sys

ICI = pathlib.Path(__file__).parent
DEPOTS = {
    "1024pix/pix": ("fe46097a7e80effb83cf47b41336fe12fd40661b", "docs/adr"),
    "thomvaill/log4brains": ("17e32021a8c5130386f17e921d4efa6da7709a66", "docs/adr"),
    "cosmos/cosmos-sdk": ("c080468085b367bc39e3dd3d8062118e0178cb8e", "docs/architecture"),
    "backstage/backstage": ("da7439128e06b3dccb3a17462098046d6a4f1c5f", "docs/architecture-decisions"),
    "alphagov/govuk-aws": ("81ee9f6e91fd8692fbf751ecf980c671c13aa3c0", "docs/architecture/decisions"),
    "alphagov/content-publisher": ("a268264bd0ccfb4956f401c328bacced0b5a1d93", "docs/adr"),
    "cloudfoundry/cloud_controller_ng": ("2d075f0f8d8d1d6ee16d7247efacf3879caafaea", "decisions"),
}
HORS = {"remplace", "refuse", "clos", "perime"}
PAS_DES_DECISIONS = ("readme", "index", "template", "process")


def lancer(*commande, ou=None):
    return subprocess.run(commande, cwd=ou, check=True, capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout


def main():
    memoire, travail = sys.argv[1], pathlib.Path(sys.argv[2])
    corrige = {(r["depot"], r["fichier"]): r["attendu"] for r in csv.DictReader(open(ICI / "corrige.csv", encoding="utf-8"))}
    ecrire = csv.writer(sys.stdout, lineterminator="\n")
    ecrire.writerow(["depot", "fichier", "attendu", "statut_lu", "lu"])
    vus = set()
    for depot, (commit, dossier) in DEPOTS.items():
        d = travail / depot.replace("/", "--")
        d.mkdir(parents=True)
        lancer("git", "init", "-q", ou=d)
        lancer("git", "remote", "add", "origin", f"https://github.com/{depot}", ou=d)
        lancer("git", "sparse-checkout", "set", "--no-cone", f"/{dossier}/", ou=d)
        lancer("git", "fetch", "-q", "--depth", "1", "--filter=blob:none", "origin", commit, ou=d)
        lancer("git", "checkout", "-q", "FETCH_HEAD", ou=d)
        lancer(memoire, "installer", ".", ou=d)
        for f in sorted((d / dossier).glob("*.md")):
            if any(m in f.stem.lower() for m in PAS_DES_DECISIONS):
                continue
            fiche = json.loads(lancer(memoire, "fiche", str(f.relative_to(d)), "--json", ou=d))
            attendu = corrige.get((depot, f.name), "autre")
            vus.add((depot, f.name))
            ecrire.writerow([depot, f.name, attendu, fiche.get("statut") or "", "hors" if fiche.get("sens") in HORS else "autre"])
    if set(corrige) - vus:
        sys.exit(f"absents des copies : {set(corrige) - vus}")


main()
