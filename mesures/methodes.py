"""Écrit les mêmes faits selon trois autres méthodes, à partir du projet « notes et recherche simple ».

    python3 methodes.py <projet en notes> <dossier de sortie>

- fichier-unique : tout dans NOTES.md, valeur en vigueur d'abord, anciennes valeurs sur la même ligne.
- registre       : une ligne de tableau par décision, numérotée, avec statut ; les comptes rendus restent à part.
- journal        : un fichier par jour, ce qui a été décidé ou dit ce jour-là, sans marquer ce qui a été remplacé.
Le fichier unique ne reprend pas les réunions hebdomadaires, qui ne font que répéter des règles.
"""
import collections, pathlib, re, shutil, sys

ACCES = {
    "fichier-unique": "La mémoire du projet est dans `NOTES.md`, un seul fichier : ce qui est en vigueur, ce qui est proposé, ce qui est refusé, puis les nouvelles récentes. Cherche dedans avec grep et lis les passages utiles avant de répondre. Si tu apprends une décision ou un fait durable, note-le au même format.\n",
    "registre": "La mémoire du projet est dans `registre.md` (une ligne par décision, avec son statut et ce qu’elle remplace) et `journal/` (réunions). Cherche dedans avec grep et lis les lignes utiles avant de répondre. Si tu apprends une décision ou un fait durable, note-le au même format.\n",
    "journal": "La mémoire du projet est dans `journal/`, un fichier par jour : ce qui a été décidé ou dit ce jour-là. Cherche dedans avec grep et lis les jours utiles avant de répondre. Si tu apprends une décision ou un fait durable, note-le au même format.\n",
}


def lire(fichier):
    _, tete, corps = fichier.read_text("utf-8").split("---\n", 2)
    champs = dict(l.split(": ", 1) for l in tete.strip().splitlines())
    titre, _, texte = corps.strip().partition("\n")
    phrase, _, suite = texte.strip().partition("\n\n")
    return {
        "nom": fichier.stem, "date": champs["maj"], "statut": champs.get("statut", ""), "titre": titre[2:],
        "phrase": phrase, "suite": suite.strip(), "texte": texte.strip(),
        "remplace": re.findall(r"\[\[(.+?)\]\]", champs.get("remplace", "")),
        "depend": re.findall(r"\[\[(.+?)\]\]", champs.get("depend_de", "")),
    }


def jour(d):
    return f"{int(d[8:])}/{d[5:7]}/{d[:4]}"


def main():
    source, sortie = map(pathlib.Path, sys.argv[1:])
    decisions = sorted((lire(f) for f in (source / "decisions").glob("*.md")), key=lambda n: (n["date"], n["nom"]))
    par_nom = {n["nom"]: n for n in decisions}
    nouvelles = [lire(f) for f in sorted((source / "journal").glob("*.md")) if not f.stem.endswith("-reunion")]
    for methode, consigne in ACCES.items():
        d = sortie / methode
        shutil.rmtree(d, ignore_errors=True)
        shutil.copytree(source, d, ignore=shutil.ignore_patterns("decisions", *(["journal"] if methode == "fichier-unique" else [])))
        (d / "AGENTS.md").write_text(consigne, "utf-8")

    def ligne(n):
        t = f"- **{n['titre']}** ({jour(n['date'])}) : {n['phrase']} {n['suite']}"
        if n["depend"]:
            t += " Dépend de : " + ", ".join(par_nom[x]["titre"] for x in n["depend"]) + "."
        avant = n["remplace"]
        while avant:
            a = par_nom[avant[0]]
            t += f" Avant : {a['phrase']} {a['suite']}"
            avant = a["remplace"]
        return " ".join(t.split()) + "\n"

    texte = "# Notes du projet\n\nTenu à jour. Les dates disent depuis quand chaque règle vaut.\n"
    for titre, statut in (("En vigueur", "valide"), ("Proposé, pas décidé", "propose"), ("Essayé et refusé", "refuse")):
        texte += f"\n## {titre}\n\n" + "".join(ligne(n) for n in sorted(decisions, key=lambda n: n["titre"]) if n["statut"] == statut)
    texte += "\n## Nouvelles récentes\n\n" + "".join(f"- **{n['titre']}** : {' '.join(n['texte'].split())}\n" for n in reversed(nouvelles))
    (sortie / "fichier-unique/NOTES.md").write_text(texte, "utf-8")

    numero = {n["nom"]: f"D-{i:04}" for i, n in enumerate(decisions, 1)}
    remplacee = {r: n["nom"] for n in decisions for r in n["remplace"]}
    signe = {"valide": "✅ en vigueur", "propose": "🟡 proposée", "refuse": "❌ refusée"}
    t = "# Registre des décisions\n\n| N° | Date | Sujet | Décision | Raison | Statut | Liens |\n| --- | --- | --- | --- | --- | --- | --- |\n"
    for n in decisions:
        statut = f"↩️ remplacée par {numero[remplacee[n['nom']]]}" if n["nom"] in remplacee else signe[n["statut"]]
        liens = [f"remplace {numero[x]}" for x in n["remplace"]] + [f"dépend de {numero[x]}" for x in n["depend"]]
        t += f"| {numero[n['nom']]} | {jour(n['date'])} | {n['titre']} | {n['phrase']} | {' '.join(n['suite'].split())} | {statut} | {', '.join(liens)} |\n"
    (sortie / "registre/registre.md").write_text(t, "utf-8")

    jours = collections.defaultdict(list)
    verbe = {"valide": "Décidé", "remplace": "Décidé", "propose": "Proposé", "refuse": "Essayé et refusé"}
    for n in decisions:
        jours[n["date"]].append(f"- {verbe[n['statut']]}, {n['titre'][0].lower() + n['titre'][1:]} : {n['phrase']} {' '.join(n['suite'].split())}\n")
    for date, lignes in jours.items():
        (sortie / f"journal/journal/{date}-decisions.md").write_text(f"# {jour(date)}\n\n" + "".join(lignes), "utf-8")
    print(len(decisions), "décisions,", len(nouvelles), "nouvelles,", len(jours), "jours")


main()
