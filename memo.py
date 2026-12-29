#!/usr/bin/env python3
"""memo : retrouver en une seule commande ce que des notes Markdown disent d'une question.

    python3 memo.py "mots de la question" ["autre question" ...]
    python3 memo.py --dans ../autre-projet "mots de la question"
    python3 memo.py --taille 9000 "mots de la question"
    python3 memo.py --installer      (dépose la règle de recherche dans AGENTS.md)

Affiche les passages entiers les plus proches, les notes plus récentes sur le
même sujet, puis les autres fichiers trouvés. Aucun format de note n'est exigé,
aucun index n'est écrit sur le disque.
"""
import math
import os
import re
import subprocess
import sys
import unicodedata

IGNORES = {".git", "node_modules", "target", ".venv", "venv", "__pycache__", ".obsidian"}
VIDES = set("""a au aux avec ce ces cet cette comme dans de des du elle en est et il ils je la le les leur lui
ma mais me mes mon ne nos notre nous on ou par pas pour qu que quel quelle quelles quels qui sa se ses si son sur ta te
tes ton tu un une vos votre vous y the of and to in is for on it that this with are was be as at by or an from
quoi quand comment combien ou faut fait faire etre avoir sont ont dit doit peut on a t d l s n c j m""".split())
FINS = ("issements", "issement", "ements", "ement", "ations", "ation", "ments", "ment", "euses", "euse", "eurs", "eur",
        "ees", "ee", "es", "er", "ez", "ent", "ait", "e", "s", "x")
DATE = re.compile(r"(20\d\d)-(\d\d)-(\d\d)")
DATE_FR = re.compile(r"\b(\d{1,2})/(\d{1,2})/(20\d\d)\b")
MOIS = {"janvier": 1, "fevrier": 2, "mars": 3, "avril": 4, "mai": 5, "juin": 6, "juillet": 7, "aout": 8, "septembre": 9,
        "octobre": 10, "novembre": 11, "decembre": 12}
DATE_MOIS = re.compile(r"\b(\d{1,2})(?:er)?\s+(janvier|fevrier|mars|avril|mai|juin|juillet|aout|septembre|octobre|novembre|decembre)\s+(20\d\d)\b")
MOT = re.compile(r"[a-z0-9]+(?:-\d+)*")
LONG_BLOC = 1500
CONSIGNES = {"AGENTS.md", "CLAUDE.md", "GEMINI.md"}
DEBUT_REGLES, FIN_REGLES = "<!-- memo : début -->", "<!-- memo : fin -->"
REGLE = ("- Avant de répondre ou de modifier du code, lance `memo \"mots de la question\"` (plusieurs sujets : un argument par "
         "sujet, dans la même commande). Il affiche les passages utiles, ce qui les cite ailleurs et les notes plus récentes. "
         "N'ouvre un fichier en plus que si cela ne suffit pas.")
IDENT = re.compile(r"\b[A-Z]{1,6}-?\d{2,4}\b")
DEBUT_IDENT = re.compile(r"^[\s|#>*_\-\[]*([A-Z]{1,6}-?\d{2,4})\b", re.M)


def plat(texte):
    """Minuscules sans accents."""
    return "".join(c for c in unicodedata.normalize("NFD", texte.lower()) if unicodedata.category(c) != "Mn")


def plat_mots(texte):
    return plat(texte).replace("œ", "oe").replace("æ", "ae")


def racine(mot):
    if mot[0].isdigit() or "-" in mot or len(mot) <= 4:
        return mot
    for fin in FINS:
        if mot.endswith(fin) and len(mot) - len(fin) >= 4:
            return mot[: -len(fin)]
    return mot


def mots(texte):
    sortie = []
    for mot in MOT.findall(plat_mots(texte)):
        if mot in VIDES or (len(mot) < 2 and not mot.isdigit()):
            continue
        sortie.append(racine(mot))
        if "-" in mot:  # « D-012 » se retrouve aussi par « 012 » ou « d »
            sortie.extend(p for p in mot.split("-") if len(p) > 1)
    return sortie


def fichiers(dossier):
    for chemin, sous, noms in os.walk(dossier):
        sous[:] = sorted(d for d in sous if d not in IGNORES and not d.startswith("."))
        for nom in sorted(noms):
            if nom.lower().endswith((".md", ".markdown", ".qmd", ".txt")) and nom not in CONSIGNES:
                complet = os.path.join(chemin, nom)
                try:
                    if os.path.getsize(complet) <= 3_000_000:
                        yield complet
                except OSError:
                    pass


def dates_git(dossier):
    """Date du dernier commit de chaque fichier, en un seul appel. Vide si ce n'est pas un dépôt."""
    try:
        sortie = subprocess.run(["git", "-C", dossier, "-c", "core.quotepath=off", "log", "--format=@%cs", "--name-only", "--no-renames"],
                                capture_output=True, text=True, timeout=20, encoding="utf-8", errors="replace").stdout
        haut = subprocess.run(["git", "-C", dossier, "rev-parse", "--show-toplevel"],
                              capture_output=True, text=True, timeout=5, encoding="utf-8", errors="replace").stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return {}
    dates, jour = {}, ""
    for ligne in sortie.splitlines():
        if ligne.startswith("@"):
            jour = ligne[1:]
        elif ligne:
            dates.setdefault(os.path.normpath(os.path.join(haut, ligne)), jour)  # le journal va du plus récent au plus ancien
    return dates


def dates_utiles(git):
    """Les dates de commit ne disent l'âge d'une note que si elles diffèrent : un dossier entré dans Git d'un coup n'apprend rien."""
    compte = {}
    for jour in git.values():
        compte[jour] = compte.get(jour, 0) + 1
    return bool(git) and max(compte.values()) <= len(git) / 2


def entete(lignes):
    """Lit un en-tête YAML simple. Rend (champs, numéro de la première ligne du corps)."""
    if not lignes or lignes[0].strip() != "---":
        return {}, 0
    champs = {}
    for i in range(1, min(len(lignes), 80)):
        if lignes[i].strip() == "---":
            return (champs, i + 1) if champs else ({}, 0)  # un simple filet en tête de note n'est pas un en-tête
        cle, deux_points, valeur = lignes[i].partition(":")
        if deux_points and cle.strip() and not cle.startswith((" ", "-")):
            champs[cle.strip().lower()] = valeur.strip().strip("\"'")
    return {}, 0


class Bloc:
    __slots__ = ("fichier", "ligne", "titres", "texte", "termes", "score", "idents")


class Note:
    __slots__ = ("chemin", "affiche", "date", "statut", "resume", "remplace", "termes_titre", "date_nom")


def decouper(lignes, debut):
    """Découpe le corps en blocs : un paragraphe par bloc, sous ses titres. Rend (ligne, titres, texte)."""
    titres, courant, depart, dans_code = [], [], None, False

    def vider():
        nonlocal courant, depart
        if courant:
            texte = "\n".join(courant).strip()
            lignes_tableau = [l for l in courant if l.lstrip().startswith("|")]
            if len(lignes_tableau) > 3 and len(texte) / len(courant) > 150:  # registre en tableau : une ligne par bloc
                for k, l in enumerate(courant):
                    if l.strip() and not re.match(r"^[\s|:\-]+$", l):
                        yield depart + k, list(titres), l.strip()
            elif len(texte) > LONG_BLOC and len(courant) > 3:  # longue liste : par paquets de lignes
                paquet, taille, d = [], 0, depart
                for k, l in enumerate(courant):
                    paquet.append(l)
                    taille += len(l) + 1
                    if taille > LONG_BLOC * 0.6:
                        yield d, list(titres), "\n".join(paquet)
                        paquet, taille, d = [], 0, depart + k + 1
                if paquet:
                    yield d, list(titres), "\n".join(paquet)
            elif texte:
                yield depart, list(titres), texte
        courant, depart = [], None

    for i in range(debut, len(lignes)):
        ligne = lignes[i]
        if ligne.lstrip().startswith("```"):
            dans_code = not dans_code
        m = None if dans_code else re.match(r"(#{1,6})\s+(.*)", ligne)
        if m:
            yield from vider()
            niveau = len(m.group(1))
            titres[:] = [t for t in titres if t[0] < niveau] + [(niveau, m.group(2).strip())]
            courant, depart = [ligne], i + 1
        elif not ligne.strip() and not dans_code:
            if courant and not (len(courant) == 1 and courant[0].startswith("#")):
                yield from vider()
        else:
            if depart is None:
                depart = i + 1
            courant.append(ligne)
    yield from vider()


def jour_valide(texte):
    m = DATE.search(texte or "")
    return m.group(0) if m else ""


def lire(dossiers):
    """Lit toutes les notes. La date d'une note : son en-tête, sinon le nom du fichier, sinon la dernière date écrite
    dans son texte qui ne dépasse pas le présent du projet, sinon son dernier commit quand les commits diffèrent."""
    notes, blocs, en_attente = [], [], []
    aujourdhui = __import__("datetime").date.today().isoformat()
    present = aujourdhui
    for dossier in dossiers:
        git = dates_git(dossier)
        git_utile = dates_utiles(git)
        present = max([present] + list(git.values()))
        for chemin in fichiers(dossier):
            try:
                texte = open(chemin, encoding="utf-8-sig", errors="replace").read()
            except OSError:
                continue
            lignes = texte.splitlines()
            champs, debut = entete(lignes)
            note = Note()
            note.chemin = chemin
            try:
                note.affiche = os.path.relpath(chemin).replace(os.sep, "/")
            except ValueError:  # autre lecteur, sous Windows
                note.affiche = chemin.replace(os.sep, "/")
            dans_nom = jour_valide(os.path.basename(chemin))
            note.date_nom = bool(dans_nom)
            explicite = ""
            for cle in ("maj", "updated", "modifie", "date", "created"):
                explicite = jour_valide(champs.get(cle, ""))
                if explicite:
                    break
            explicite = explicite or dans_nom
            note.date = explicite
            if explicite:
                present = max(present, explicite)
            else:
                jours = ["%s-%02d-%02d" % (a, int(m_), int(j)) for j, m_, a in DATE_FR.findall(texte)
                         if 1 <= int(m_) <= 12 and 1 <= int(j) <= 31]
                jours += [m.group(0) for m in DATE.finditer(texte)]
                jours += ["%s-%02d-%02d" % (a, MOIS[m_], int(j)) for j, m_, a in DATE_MOIS.findall(plat(texte)) if int(j) <= 31]
                du_fichier = git.get(os.path.normpath(os.path.abspath(chemin)), "") if git_utile else ""
                en_attente.append((note, jours, du_fichier))
            note.statut = champs.get("statut", champs.get("status", ""))
            note.resume = champs.get("resume", champs.get("description", champs.get("summary", "")))
            note.remplace = [plat(x.strip()) for x in re.findall(r"\[\[([^\]|#]+)\]\]", champs.get("remplace", ""))]
            base = os.path.splitext(os.path.basename(chemin))[0]
            note.termes_titre = set(mots(base + " " + note.resume + " " + champs.get("sujets", "") + " " + champs.get("aliases", "")))
            notes.append(note)
            for ligne, titres, corps in decouper(lignes, debut):
                bloc = Bloc()
                bloc.fichier, bloc.ligne, bloc.texte = note, ligne, corps
                bloc.titres = " > ".join(t for _, t in titres)
                compte = {}
                for mot in mots(corps):
                    compte[mot] = compte.get(mot, 0) + 1
                for mot in mots(bloc.titres):
                    compte[mot] = compte.get(mot, 0) + 1
                bloc.termes = compte
                bloc.idents = set(IDENT.findall(corps))
                blocs.append(bloc)
    # Une échéance à venir écrite dans une note n'est pas sa date. Mais si beaucoup de notes n'ont que des dates
    # « à venir », c'est que le projet vit à une autre date que cet ordinateur : on ne plafonne plus.
    datees = [jours for _, jours, _ in en_attente if jours]
    if datees and sum(1 for jours in datees if min(jours) > present) > len(datees) / 3:
        present = "9999"
    for note, jours, du_fichier in en_attente:
        jours = [j for j in jours if j <= present]
        note.date = max(jours) if jours else du_fichier
    return notes, blocs


def classer(question, blocs, frequence, moyenne):
    termes = list(dict.fromkeys(mots(question)))
    if not termes:
        return [], termes
    n = len(blocs)
    poids = {t: math.log(1 + (n - frequence.get(t, 0) + 0.5) / (frequence.get(t, 0) + 0.5)) for t in termes}
    total = sum(poids.values()) or 1.0
    trouves = []
    for bloc in blocs:
        score, couvert = 0.0, 0.0
        longueur = sum(bloc.termes.values()) or 1
        for t in termes:
            f = bloc.termes.get(t, 0)
            if f:
                score += poids[t] * f * 2.2 / (f + 1.2 * (0.25 + 0.75 * longueur / moyenne))
                couvert += poids[t]
            elif t in bloc.fichier.termes_titre:
                score += poids[t] * 0.5
                couvert += poids[t] * 0.5
        if score and couvert:
            bloc.score = score * (0.4 + 0.6 * couvert / total)
            trouves.append((bloc.score, bloc))
    trouves.sort(key=lambda x: -x[0])
    return [b for _, b in trouves], termes


def ligne_titre(bloc, remplacee_par, marque=""):
    note = bloc.fichier
    morceaux = ["%s:%d" % (note.affiche, bloc.ligne)]
    if note.date:
        morceaux.append(note.date)
    if note.statut:
        morceaux.append("statut : " + note.statut)
    cle = plat(os.path.splitext(os.path.basename(note.chemin))[0])
    if cle in remplacee_par:
        morceaux.append("REMPLACÉE PAR " + ", ".join(remplacee_par[cle]))
    return "### %s%s" % (marque, " · ".join(morceaux))


def extrait(texte, ident, largeur=450):
    """Les phrases autour de chaque mention de l'identifiant, sans dépasser la largeur."""
    morceaux, fin_precedente = [], -1
    for m in re.finditer(r"(?<![\w-])%s(?![\w-]|\.\d)" % re.escape(ident), texte):
        a, z = max(0, m.start() - 160), min(len(texte), m.end() + 240)
        if a <= fin_precedente and morceaux:
            morceaux[-1] = (morceaux[-1][0], z)
        else:
            morceaux.append((a, z))
        fin_precedente = z
    sortie = " […] ".join(texte[a:z].replace("\n", " ").strip() for a, z in morceaux)
    return sortie if len(sortie) <= largeur else sortie[:largeur] + " […]"


def citations(choisis, blocs, par_ident, deja_blocs):
    """Ce qui cite, ailleurs, les identifiants définis dans les passages affichés (D-012, Q48...), le plus récent d'abord."""
    files, vus, trop = [], set(), []
    for bloc in choisis[:6]:
        for ident in dict.fromkeys(DEBUT_IDENT.findall(bloc.texte)):
            if ident in vus:
                continue
            vus.add(ident)
            citants = [b for b in par_ident.get(ident, ()) if id(b) not in deja_blocs]
            if len(citants) > 150:
                trop.append((ident, len(citants)))
            elif citants:
                citants.sort(key=lambda b: (b.fichier.date, b.fichier.date_nom, b.fichier.chemin != bloc.fichier.chemin), reverse=True)
                files.append((ident, citants))
    lignes, reste = [], []
    while any(c for _, c in files):  # un tour par identifiant, pour qu'aucun ne prenne toute la place
        for ident, citants in files:
            if not citants:
                continue
            b = citants.pop(0)
            if id(b) in deja_blocs:
                continue
            deja_blocs.add(id(b))
            if len(lignes) < 6:
                lignes.append("- %s:%d%s cite %s : %s" % (b.fichier.affiche, b.ligne, " (%s)" % b.fichier.date if b.fichier.date else "",
                                                    ident, extrait(b.texte, ident)))
            else:
                reste.append("%s:%d" % (b.fichier.affiche, b.ligne))
    return lignes, reste, trop


def repondre(question, blocs, frequence, moyenne, remplacee_par, taille, par_ident):
    classes, termes = classer(question, blocs, frequence, moyenne)
    sortie = ["## " + question]
    if not termes:
        sortie.append("Ces mots sont trop courants ou trop courts pour être cherchés : rien n'a été cherché. Ajoute des mots précis.")
        return "\n".join(sortie)
    if not classes:
        sortie.append("Aucun passage ne contient ces mots. Cela ne prouve pas que l'information n'existe pas : "
                      "essaie d'autres mots (synonymes, terme technique) ou `grep`.")
        return "\n".join(sortie)
    seuil = classes[0].score * 0.35
    racines = [t for t in termes if len(t) > 2]

    def montre(bloc, largeur=LONG_BLOC):
        """Le passage, ou sa partie autour du premier mot cherché quand il est trop long."""
        if len(bloc.texte) <= largeur:
            return bloc.texte
        bas = plat(bloc.texte)
        places = [bas.find(t) for t in racines if bas.find(t) >= 0] if len(bas) == len(bloc.texte) else []
        debut = max(0, min(places) - largeur // 4) if places else 0
        return ("[…] " if debut else "") + bloc.texte[debut:debut + largeur] + " […]"

    choisis, reste, vus, ecartes = [], taille, {}, []
    for bloc in classes:
        if bloc.score < seuil:
            break
        if reste < 200 or vus.get(bloc.fichier.chemin, 0) >= 3:
            ecartes.append(bloc)
            continue
        texte = montre(bloc)
        if len(texte) > reste and choisis:
            ecartes.append(bloc)
            continue
        choisis.append(bloc)
        vus[bloc.fichier.chemin] = vus.get(bloc.fichier.chemin, 0) + 1
        reste -= len(texte) + 80
    # Notes plus récentes sur le même sujet : toujours annoncées, même mal classées.
    date_montree = max((b.fichier.date for b in choisis if b.fichier.date), default="")
    recents, deja = [], {b.fichier.chemin for b in choisis}
    meilleur = {}
    # « Plus récent » se dit seulement d'une note datée après les premiers passages montrés.
    reference = max((b.fichier.date for b in choisis[:3] if b.fichier.date), default="") or date_montree
    for bloc in classes[:400]:
        if bloc.score < classes[0].score * 0.12:
            break
        c = bloc.fichier.chemin
        if c not in deja and c not in meilleur and reference and bloc.fichier.date > reference:
            meilleur[c] = bloc
    for bloc in sorted(meilleur.values(), key=lambda b: (b.fichier.date, b.score), reverse=True)[:3]:
        recents.append(bloc)
        deja.add(bloc.fichier.chemin)
    for bloc in choisis:
        sortie.append(ligne_titre(bloc, remplacee_par))
        if bloc.titres and not bloc.texte.startswith("#"):
            sortie.append("(%s)" % bloc.titres)
        sortie.append(montre(bloc))
    if recents:
        sortie.append("")
        sortie.append("**Plus récent sur le même sujet (à lire avant de conclure) :**")
        for bloc in recents:
            sortie.append(ligne_titre(bloc, remplacee_par, "PLUS RÉCENT · "))
            sortie.append(montre(bloc, 700))
    cite, cite_reste, trop = citations(choisis, blocs, par_ident, {id(b) for b in choisis + recents})
    for ident, nombre in trop:
        sortie.append("")
        sortie.append("%s est cité dans %d autres passages : trop pour les afficher ici. Cherche-le avec `grep -rn \"%s\"` avant de conclure." % (ident, nombre, ident))
    if cite:
        sortie.append("")
        sortie.append("**Ailleurs, ce qui cite ces passages (une note récente peut les remettre en cause) :**")
        sortie.extend(cite)
        if cite_reste:
            sortie.append("Citations non affichées (%d) : %s" % (len(cite_reste), " ; ".join(cite_reste[:15])))
    memes = [b for b in ecartes if b.fichier.chemin in deja and b not in recents]
    if memes:
        sortie.append("")
        sortie.append("Autres passages proches dans les fichiers déjà cités, non affichés (%d) : %s" % (
            len(memes), " ; ".join("%s:%d" % (b.fichier.affiche, b.ligne) for b in memes[:12])))
    autres, comptes = [], {}
    for bloc in classes:
        c = bloc.fichier.chemin
        if c not in deja and c not in comptes:
            comptes[c] = bloc
    for bloc in list(comptes.values())[:12]:
        autres.append("%s:%d%s" % (bloc.fichier.affiche, bloc.ligne, " (%s)" % bloc.fichier.date if bloc.fichier.date else ""))
    if autres:
        sortie.append("")
        sortie.append("Autres fichiers trouvés, non affichés (%d en tout) : %s" % (len(comptes), " ; ".join(autres)))
    if date_montree == "" and not recents:
        sortie.append("(Aucune date trouvée dans ces notes : rien ne dit laquelle est la plus récente.)")
    return "\n".join(sortie)


def ecrire(chemin, texte):
    """Écrit à côté puis remplace : un arrêt en cours de route laisse l'ancien fichier entier."""
    provisoire = chemin + ".memo-tmp"
    with open(provisoire, "w", encoding="utf-8", newline="") as f:
        f.write(texte)
    os.replace(provisoire, chemin)


def installer():
    """Dépose la règle de recherche dans AGENTS.md, sans toucher au reste. Sans question, sans effet la seconde fois."""
    if __import__("shutil").which("memo"):
        commande = "memo"
    else:  # pas de commande `memo` installée : la règle nomme ce fichier
        ici = os.path.abspath(__file__)
        try:
            relatif = os.path.relpath(ici)
        except ValueError:
            relatif = ".."
        commande = "python3 " + (ici if relatif.startswith("..") else relatif).replace(os.sep, "/")
    regle = REGLE.replace('`memo "', '`%s "' % commande)
    texte = open("AGENTS.md", encoding="utf-8-sig", newline="").read() if os.path.exists("AGENTS.md") else "# Règles pour toute IA\n\n"
    if DEBUT_REGLES in texte and FIN_REGLES in texte:
        print("Règle de recherche déjà présente dans AGENTS.md.")
        return 0
    fin = "\r\n" if "\r\n" in texte else "\n"
    lignes = texte.split(fin)
    ancienne = next((i for i, l in enumerate(lignes) if l.startswith("- Avant de répondre") and "grep" in l), None)
    if ancienne is not None:  # la règle remplace celle qui demandait de chercher avec grep, et garde la fin de la ligne
        _, coupe, suite = lignes[ancienne].partition("notes utiles.")
        lignes[ancienne:ancienne + 1] = [DEBUT_REGLES, regle + (suite if coupe else ""), FIN_REGLES]
    else:  # sinon à la fin : jamais au milieu d'un en-tête ou d'un bloc de code
        while lignes and not lignes[-1].strip():
            lignes.pop()
        lignes += ["", DEBUT_REGLES, regle, FIN_REGLES, ""]
    try:
        ecrire("AGENTS.md", fin.join(lignes) if lignes[-1] == "" else fin.join(lignes) + fin)
    except OSError as erreur:
        print("AGENTS.md n'a pas pu être écrit (%s). Rien n'est changé." % erreur)
        return 1
    print("Règle de recherche déposée dans AGENTS.md.")
    if not os.path.exists("CLAUDE.md"):
        ecrire("CLAUDE.md", "@AGENTS.md\n")
    elif "AGENTS.md" not in open("CLAUDE.md", encoding="utf-8", errors="replace").read():
        print("Attention : CLAUDE.md existe et ne cite pas AGENTS.md. Ajoute-lui la ligne « @AGENTS.md » pour que la règle soit chargée.")
    return 0


def main(arguments):
    dossiers, questions, taille = ["."], [], 4500
    i = 0
    while i < len(arguments):
        a = arguments[i]
        if a in ("-h", "--help", "--aide"):
            print(__doc__)
            return 0
        if a == "--installer":
            return installer()
        if a == "--dans" and i + 1 < len(arguments):
            dossiers.append(arguments[i + 1])
            i += 2
        elif a == "--taille" and i + 1 < len(arguments):
            if not arguments[i + 1].isdigit():
                print("--taille attend un nombre de caractères, par exemple --taille 9000.")
                return 2
            taille = max(1000, int(arguments[i + 1]))
            i += 2
        else:
            questions.append(a)
            i += 1
    if not questions:
        print(__doc__)
        return 2
    for d in dossiers:
        if not os.path.isdir(d):
            print("Dossier introuvable : " + d)
            return 2
    uniques = []  # un dossier déjà contenu dans un autre n'est pas relu
    for d in dossiers:
        reel = os.path.realpath(d)
        if not any(reel == u or reel.startswith(u + os.sep) for u in uniques):
            uniques = [u for u in uniques if not u.startswith(reel + os.sep)] + [reel]
    dossiers = uniques
    notes, blocs = lire(dossiers)
    if not blocs:
        print("Aucune note Markdown ici.")
        return 1
    frequence = {}
    for bloc in blocs:
        for t in bloc.termes:
            frequence[t] = frequence.get(t, 0) + 1
    moyenne = sum(sum(b.termes.values()) for b in blocs) / len(blocs)
    remplacee_par = {}
    for note in notes:
        for cible in note.remplace:
            remplacee_par.setdefault(os.path.basename(cible), []).append(note.affiche)
    par_ident = {}
    for bloc in blocs:
        for ident in bloc.idents:
            par_ident.setdefault(ident, []).append(bloc)
    par_question = max(1500, min(3000, taille * 8 // (3 * len(questions)))) if len(questions) > 1 else taille
    print("\n\n".join(repondre(q, blocs, frequence, moyenne, remplacee_par, par_question, par_ident) for q in questions))
    return 0


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass
    sys.exit(main(sys.argv[1:]))
