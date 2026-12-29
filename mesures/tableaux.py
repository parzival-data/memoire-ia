"""Contrôle les résultats et récrit les tableaux des deux pages.

    python3 tableaux.py              récrit les tableaux de README.md et README.fr.md
    python3 tableaux.py --verifier   échoue si un résultat est incomplet ou un tableau périmé

Un essai avec une IA est un dossier qui contient `campagne.toml`, `essais.csv`, `verdicts.csv`, `reponses/` et `consignes/`.
Aucun chiffre ne s'écrit à la main entre deux marques « tableau ». Python 3.11 ou plus, sans rien installer.
"""
import collections, csv, itertools, math, pathlib, re, statistics, sys, tomllib

ICI = pathlib.Path(__file__).parent
PAGES = {"en": ICI / "README.md", "fr": ICI / "README.fr.md"}
NOMS = {
    "memoire": ("memoire", "memoire"),
    "grep": ("Linked notes + `grep`", "Notes reliées + `grep`"),
    "grep-temoin": ("Linked notes + `grep`, control runs", "Notes reliées + `grep`, essais témoins"),
    "memoire-reponses-courtes": ("memoire, short answers (experimental)", "memoire, réponses courtes (à l'essai)"),
    "qmd": ("Linked notes + QMD", "Notes reliées + QMD"),
    "basic-memory": ("Linked notes + Basic Memory", "Notes reliées + Basic Memory"),
    "fichier-unique": ("One single file", "Fichier unique"),
    "registre": ("Decision register (one table)", "Registre de décisions (un tableau)"),
    "journal": ("Journal only", "Journal seul"),
    "bm25": ("Standard ranking (BM25)", "Classement standard (BM25)"),
    "simple": ("Word count (like `grep`)", "Compte des mots (comme `grep`)"),
}
VERDICTS = {"juste", "faux", "grave", "ne-sait-pas"}


def lire(fichier):
    with open(fichier, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def nombre(n, langue):
    return f"{n:,}".replace(",", "," if langue == "en" else " ")


def signes(ecarts):
    """Chance d'un écart au moins aussi grand si les deux méthodes se valaient (échange exact, deux côtés)."""
    ecarts = [e for e in ecarts if e]
    if not ecarts:
        return 1.0
    total = abs(sum(ecarts))
    if len(ecarts) <= 16:
        cas = [abs(sum(s * e for s, e in zip(S, ecarts))) for S in itertools.product((1, -1), repeat=len(ecarts))]
        return sum(c >= total - 1e-9 for c in cas) / len(cas)
    # Au-delà, les écarts sont de petits entiers : on compte exactement chaque somme possible.
    sommes = collections.Counter({0: 1})
    for e in ecarts:
        suite = collections.Counter()
        for s, n in sommes.items():
            suite[s + e] += n
            suite[s - e] += n
        sommes = suite
    return sum(n for s, n in sommes.items() if abs(s) >= total - 1e-9) / 2 ** len(ecarts)


def cdf_student(t, d):
    if t < 0:
        return 1 - cdf_student(-t, d)
    c = math.exp(math.lgamma((d + 1) / 2) - math.lgamma(d / 2)) / math.sqrt(d * math.pi)
    f = lambda x: (1 + x * x / d) ** (-(d + 1) / 2)
    n = 2000
    h = t / n
    return 0.5 + c * h / 3 * (f(0) + f(t) + sum((4 if i % 2 else 2) * f(i * h) for i in range(1, n)))


def quantile_student(p, d):
    bas, haut = 0, 200
    for _ in range(60):
        milieu = (bas + haut) / 2
        bas, haut = (milieu, haut) if cdf_student(milieu, d) < p else (bas, milieu)
    return bas


def intervalle(cellules, risque=0.025):
    """Moyenne et intervalle à 95 % d'écarts {(question, conversation): écart}, autant de réponses par question.

    Les réponses à une même question se ressemblent, celles d'une même conversation aussi : la variance compte les
    deux. Deux questions fictives, +1 et -1, élargissent l'intervalle, trop étroit quand presque tout est juste.
    """
    n, t = len({q for q, _ in cellules}), len(cellules)
    m = statistics.mean(cellules.values())
    par_question, par_conversation = collections.defaultdict(float), collections.defaultdict(float)
    for (q, c), x in cellules.items():
        par_question[q] += x - m
        par_conversation[c] += x - m
    vq = sum(x * x for x in par_question.values()) / t**2
    vc = sum(x * x for x in par_conversation.values()) / t**2
    vr = sum((x - m) ** 2 for x in cellules.values()) / t**2
    v = (max(vq, vq + vc - vr) * n * n + 2 + 2 * n * m * m / (n + 2)) / ((n + 1) * (n + 2))
    marge = quantile_student(1 - risque, max(1, min(n + 1, len(par_conversation) - 1))) * math.sqrt(v)
    centre = m * n / (n + 2)
    return m, centre - marge, centre + marge


def holm(probas):
    """Corrige quand plusieurs méthodes sont comparées à la même référence."""
    sortie, plancher = {}, 0.0
    for i, (cle, p) in enumerate(sorted(probas.items(), key=lambda x: x[1])):
        plancher = max(plancher, min(1.0, p * (len(probas) - i)))
        sortie[cle] = plancher
    return sortie


class Campagne:
    def __init__(self, dossier):
        self.dossier = dossier
        self.infos = tomllib.loads((dossier / "campagne.toml").read_text("utf-8"))
        self.essais = {e["essai"]: e for e in lire(dossier / "essais.csv")}
        self.verdicts = lire(dossier / "verdicts.csv")
        self.ref = self.infos["reference"]
        # Des essais d'une autre campagne peuvent servir de référence, sans être recopiés.
        self.chez = {e: dossier for e in self.essais}
        for nom, essais in self.infos.get("reprend", {}).items():
            autre = dossier.parent / nom
            pris = {str(e) for e in essais}
            self.essais |= {e["essai"]: e for e in lire(autre / "essais.csv") if e["essai"] in pris}
            self.verdicts += [v for v in lire(autre / "verdicts.csv") if v["essai"] in pris]
            self.chez |= {e: autre for e in pris}
        self.erreurs = []
        self.controler()

    def controler(self):
        dire = lambda t: self.erreurs.append(f"{self.dossier.name} : {t}")
        vus = collections.Counter((v["essai"], v["question"]) for v in self.verdicts)
        par_essai = collections.Counter(e for e, _ in vus)
        for cle, n in vus.items():
            if n > 1:
                dire(f"verdict en double {cle}")
        for v in self.verdicts:
            if v["essai"] not in self.essais:
                dire(f"verdict sans essai {v['essai']}")
            if v["verdict"] not in VERDICTS:
                dire(f"verdict inconnu {v['verdict']}")
            if v["verdict"] in ("faux", "grave") and v["cause"] not in ("outil", "ia"):
                dire(f"faute sans cause : {v['essai']}, question {v['question']}")
        for nom, e in self.essais.items():
            for sous in ("reponses", "consignes"):
                if not any((self.chez[nom] / sous).glob(nom + ".*")):
                    dire(f"{sous}/{nom} absent")
            if par_essai[nom] != self.infos["questions_par_essai"]:
                dire(f"essai {nom} : {par_essai[nom]} verdicts au lieu de {self.infos['questions_par_essai']}")
        cases = collections.defaultdict(collections.Counter)
        for e in self.essais.values():
            cases[e["methode"]][(e["modele"], e["passage"], e["lot"])] += 1
        self.pareil = {m: c == cases[self.ref] for m, c in cases.items()}
        self.methodes = [self.ref] + [m for m in NOMS if m in cases and m != self.ref]
        for m in cases:
            if m not in NOMS:
                dire(f"méthode inconnue {m}")

    def comparer(self, methode):
        """Écart de justesse en points (moyenne, bas, haut) et rapports de texte lu, ou None si les passages diffèrent.

        Une cellule est une réponse des deux méthodes à la même question, par le même modèle, au même passage.
        Le texte n'est connu que par conversation : un rapport par modèle et par lot, sans intervalle.
        """
        if not self.pareil[methode]:
            return None
        cellules = collections.Counter()
        for v in self.verdicts:
            e = self.essais[v["essai"]]
            if e["methode"] in (methode, self.ref):
                signe = 1 if e["methode"] == methode else -1
                cellules[v["question"], (e["modele"], e["passage"], e["lot"])] += signe * (v["verdict"] == "juste")
        textes = collections.defaultdict(list)
        for e in self.essais.values():
            textes[e["methode"], e["modele"], e["lot"]].append(math.log(int(e["tokens"])))
        cases = {c[1:] for c in textes if c[0] == methode}
        rapports = [math.exp(statistics.mean(textes[(methode, *c)]) - statistics.mean(textes[(self.ref, *c)])) for c in cases]
        return [100 * x for x in intervalle(cellules)], rapports

    def tableau(self, langue):
        fr = langue == "fr"
        compares = {m: self.comparer(m) for m in self.methodes[1:]}
        ref = NOMS[self.ref][fr]
        L = [
            f"| Méthode | Bonnes réponses | Fautes graves | Texte lu (tokens, moyenne) | Écart de bonnes réponses avec « {ref} » | Texte lu, face à « {ref} » |" if fr
            else f"| Method | Right answers | Serious errors | Text read (tokens, mean) | Gap in right answers with “{ref}” | Text read, against “{ref}” |",
            "| --- | --- | --- | --- | --- | --- |",
        ]
        for m in self.methodes:
            V = [v for v in self.verdicts if self.essais[v["essai"]]["methode"] == m]
            E = [int(e["tokens"]) for e in self.essais.values() if e["methode"] == m]
            graves = [v for v in V if v["verdict"] == "grave"]
            moyenne = round(sum(E) / len(E) / 100) * 100
            if m == self.ref:
                ecart = "référence | référence" if fr else "reference | reference"
            elif not compares[m]:
                ecart = "trop peu d'essais | trop peu d'essais" if fr else "too few runs | too few runs"
            else:
                (milieu, bas, haut), rapports = compares[m]
                signe = lambda x: f"{x:+.1f}".replace("-", "−").replace(".", "," if fr else ".")
                moins = sum(r < 1 for r in rapports)
                ecart = (f"{signe(milieu)} points, entre {signe(bas)} et {signe(haut)} | moins dans {moins} cas sur {len(rapports)}" if fr
                         else f"{signe(milieu)} points, between {signe(bas)} and {signe(haut)} | less in {moins} of {len(rapports)} cases")
            justes = sum(v["verdict"] == "juste" for v in V)
            entre = "sur" if fr else "of"
            L.append(f"| {NOMS[m][fr]} | {justes} {entre} {len(V)} | {len(graves)} | {nombre(moyenne, langue)} | {ecart} |")
        return L

    def modeles(self, langue):
        fr = langue == "fr"
        noms = sorted({e["modele"] for e in self.essais.values()})
        ms = [m for m in self.methodes if self.pareil[m]]
        L = [("| Modèle | " if fr else "| Model | ") + " | ".join(NOMS[m][fr] for m in ms) + " |", "| --- |" + " --- |" * len(ms)]
        for modele in noms:
            cases = []
            for m in ms:
                ids = {n for n, e in self.essais.items() if e["methode"] == m and e["modele"] == modele}
                V = [v for v in self.verdicts if v["essai"] in ids]
                t = [int(self.essais[i]["tokens"]) for i in ids]
                cases.append(f"{sum(v['verdict'] == 'juste' for v in V)} {'sur' if fr else 'of'} {len(V)}, {nombre(round(sum(t) / len(t) / 100) * 100, langue)} tokens" if ids else "–")
            L.append(f"| {modele} | " + " | ".join(cases) + " |")
        return L


def recherche(langue):
    fr = langue == "fr"
    R = lire(ICI / "recherche/resultats.csv")
    rang = {(r["methode"], r["langue"], r["groupe"], r["question"]): int(r["rang"]) for r in R}
    lots = {(r["langue"], r["groupe"], r["question"]): r["lot"] for r in R}
    ordre = lire(ICI / "recherche/questions.csv")
    L = ["| Recherche | Bonne page en premier | Dans les six premières | Écart avec `memoire` |" if fr
         else "| Search | Right page first | In the first six | Gap with `memoire` |", "| --- | --- | --- | --- |"]
    # Une question et sa traduction ne comptent que pour une dans la comparaison.
    premiers = {m: [sum(rang[(m, l, q["groupe"], q[l])] == 1 for l in ("fr", "en")) for q in ordre] for m in ("memoire", "bm25", "grep")}
    p = holm({m: signes([a - b for a, b in zip(premiers["memoire"], premiers[m])]) for m in ("bm25", "grep")})
    for m in ("memoire", "bm25", "grep"):
        r = [v for c, v in rang.items() if c[0] == m]
        nom = {"memoire": "`memoire`"}.get(m, NOMS["simple" if m == "grep" else m][fr])
        ecart = "–" if m == "memoire" else ("prouvé" if fr else "proven") if p[m] < 0.05 else ("non prouvé" if fr else "not proven")
        de = "sur" if fr else "of"
        L.append(f"| {nom} | {sum(x == 1 for x in r)} {de} {len(r)} | {sum(x > 0 for x in r)} {de} {len(r)} | {ecart} |")
    assert len(lots) * 3 == len(rang) == len(R), "question en double ou absente"
    return L


def statuts(langue):
    fr = langue == "fr"
    R = lire(ICI / "statuts/resultats.csv")
    L = ["| Dépôt public | Décisions lues | Abandonnées, reconnues | Fausses alertes |" if fr
         else "| Public repository | Decisions read | Abandoned, recognised | False alarms |", "| --- | --- | --- | --- |"]
    de = "sur" if fr else "of"
    def ligne(nom, S):
        hors = [r for r in S if r["attendu"] == "hors"]
        faux = sum(r["attendu"] == "autre" and r["lu"] == "hors" for r in S)
        return f"| {nom} | {len(S)} | {sum(r['lu'] == 'hors' for r in hors)} {de} {len(hors)} | {faux} |"
    R = [r for r in R if r["attendu"] != "ambigu"]
    for d in dict.fromkeys(r["depot"] for r in R):
        L.append(ligne(f"[{d}](https://github.com/{d})", [r for r in R if r["depot"] == d]))
    return L + [ligne("**Total**", R)]


def mise_a_jour(langue):
    """Notes rendues fausses par une décision : corrigées, seulement signalées ou manquées."""
    fr = langue == "fr"
    dossier = ICI / "2026-12-mise-a-jour"
    R, cout = lire(dossier / "resultats.csv"), {c["methode"]: c["charge_30000"] for c in lire(dossier / "cout.csv")}
    noms = {"memoire": ("`memoire`", "`memoire`"), "grep": ("Notes + `grep`", "Notes + `grep`"),
            "meme-consigne-sans-memoire": ("Notes + `grep`, with the `memoire` instructions", "Notes + `grep`, avec la consigne de `memoire`")}
    L = ["| Méthode | Décisions avec une note manquée | Notes manquées | Notes seulement signalées | Texte relu, face à `grep` |" if fr
         else "| Method | Decisions with a missed note | Missed notes | Notes only flagged | Text reread, against `grep` |", "| --- | --- | --- | --- | --- |"]
    de = "sur" if fr else "of"
    for m, nom in noms.items():
        fausses = [r for r in R if r["methode"] == m and r["resultat"] in ("corrigee", "signalee", "manquee")]
        compte = collections.Counter(r["resultat"] for r in fausses)
        touchees = {r["decision"] for r in fausses if r["resultat"] == "manquee"}
        toutes = {r["decision"] for r in fausses}
        ratio = cout[m].replace(".", "," if fr else ".")
        L.append(f"| {nom[fr]} | {len(touchees)} {de} {len(toutes)} | {compte['manquee']} {de} {len(fausses)} | {compte['signalee']} | × {ratio} |")
    return L


def fautes(langue):
    """Toutes les fautes de `memoire` et de sa référence, essai par essai, le plus récent d'abord."""
    fr = langue == "fr"
    L = ["| Version de `memoire` | Recherche | Réponses | Fautes graves | Questions touchées par une faute grave | Autres erreurs | Dont : la recherche n'a jamais montré la source |" if fr
         else "| `memoire` version | Search | Answers | Serious errors | Questions with a serious error | Other errors | Of which: the search never showed the source |",
         "| --- | --- | --- | --- | --- | --- | --- |"]
    campagnes = [c for c in (Campagne(f.parent) for f in ICI.glob("*/campagne.toml")) if "memoire" in c.methodes]
    for c in sorted(campagnes, key=lambda c: min(int(e) for e in c.essais), reverse=True):
        for m in ("memoire", c.ref):
            V = [v for v in c.verdicts if c.essais[v["essai"]]["methode"] == m]
            graves = sum(v["verdict"] == "grave" for v in V)
            touchees = len({v["question"] for v in V if v["verdict"] == "grave"})
            posees = len({v["question"] for v in V})
            autres = sum(v["verdict"] in ("faux", "ne-sait-pas") for v in V)
            outil = sum(v["cause"] == "outil" for v in V)
            L.append(f"| {c.infos['commit']} | {NOMS[m][fr]} | {len(V)} | **{graves}** | {touchees} {'sur' if fr else 'of'} {posees} | {autres} | {outil} |")
    return L


COMMUN = {
    "notes-simples": ("Simple notes + `grep` + instructions", "Notes simples + `grep` + consigne"),
    "memo": ("The same, with `memo` for searching", "Les mêmes, avec `memo` pour chercher"),
    "memoire": ("`memoire`, 1.0.0 in preparation", "`memoire`, 1.0.0 en préparation"),
    "memoire-allege": ("`memoire`, lightened version, stopped halfway", "`memoire`, version allégée, arrêtée à la moitié"),
}


def lire_commun():
    dossier = ICI / "2026-12-essai-commun"
    garder = lambda f: [r for r in lire(dossier / f) if r["passage"] == "retenu"]
    return garder("verdicts.csv"), garder("notes.csv"), garder("cout.csv")


def essai_commun(langue):
    """Trois outils face aux notes simples. Risque divisé par trois, car trois comparaisons à la même référence."""
    fr, risque = langue == "fr", 0.025 / 3
    V, N, C = lire_commun()
    signe = lambda x: f"{x:+.1f}".replace("-", "−").replace(".", "," if fr else ".")
    fois = lambda x: f"{x:.2f}".replace(".", "," if fr else ".")
    de, entre, et = ("sur", "entre", "et") if fr else ("of", "between", "and")
    L = ["| Méthode | Bonnes réponses | Écart avec les notes simples | Fautes graves (dues à l'outil) | Décisions avec une note manquée | Texte relu, face aux notes simples |" if fr
         else "| Method | Right answers | Gap with simple notes | Serious errors (caused by the tool) | Decisions with a missed note | Text reread, against simple notes |",
         "| --- | --- | --- | --- | --- | --- |"]
    juste = {(r["methode"], r["seance"][1:], r["question"]): r["verdict"] == "juste" for r in V}
    cout = {(r["methode"], r["seance"][1:]): int(r["charge_30000"]) for r in C}
    for m, nom in COMMUN.items():
        R = [r for r in V if r["methode"] == m]
        graves = [r for r in R if r["verdict"] == "grave"]
        seances = sorted({r["seance"][1:] for r in R})
        manquees = {(r["seance"], r["decision"]) for r in N if r["methode"] == m and r["verdict"] == "manquée"}
        ecart = texte = "référence" if fr else "reference"
        if m != "notes-simples":
            d = [math.log(cout[m, s] / cout["notes-simples", s]) for s in seances]
            texte = f"× {fois(math.exp(statistics.mean(d)))}"
            if len(seances) == 24:
                e = {(q, s): juste[m, s, q] - juste["notes-simples", s, q] for x, s, q in juste if x == m}
                a, b, c = [100 * x for x in intervalle(e, risque)]
                ecart = f"{signe(a)} points, {entre} {signe(b)} {et} {signe(c)}"
                marge = quantile_student(1 - risque, 23) * statistics.stdev(d) / 24 ** 0.5
                texte += f", {entre} {fois(math.exp(statistics.mean(d) - marge))} {et} {fois(math.exp(statistics.mean(d) + marge))}"
            else:
                ecart = "non calculé" if fr else "not computed"
        outil = sum(r["cause"] == "outil" for r in graves)
        L.append(f"| {nom[fr]} | {sum(r['verdict'] == 'juste' for r in R)} {de} {len(R)} | {ecart} | {len(graves)} ({outil}) | {len(manquees)} {de} {2 * len(seances)} | {texte} |")
    return L


def essai_commun_modeles(langue):
    fr = langue == "fr"
    V, N, _ = lire_commun()
    noms = [m for m in COMMUN if m != "memoire-allege"]
    L = [("| Modèle | " if fr else "| Model | ") + " | ".join(COMMUN[m][fr] for m in noms) + " |", "| --- |" + " --- |" * len(noms)]
    for modele in ("sonnet", "haiku"):
        cases = []
        for m in noms:
            R = [r for r in V if (r["methode"], r["modele"]) == (m, modele)]
            j, g = (sum(r["verdict"] == v for r in R) for v in ("juste", "grave"))
            d = len({(r["seance"], r["decision"]) for r in N if (r["methode"], r["modele"], r["verdict"]) == (m, modele, "manquée")})
            cases.append(f"{j} justes sur {len(R)}, fautes graves : {g}, décisions manquées : {d}" if fr else f"{j} right of {len(R)}, serious errors: {g}, missed decisions: {d}")
        L.append(f"| {modele} | " + " | ".join(cases) + " |")
    return L


def liens(langue):
    fr = langue == "fr"
    # Les conversations dont la réponse n'a pas été gardée ne comptent pas : personne ne peut les vérifier.
    R = [r for r in lire(ICI / "2026-12-liens/suites/resultats.csv") if r["reponse_gardee"] == "oui"]
    noms = {"notes-simples": ("Simple notes + `grep` + instructions", "Notes simples + `grep` + consigne"),
            "liens-ecrits": ("The same, with written links", "Les mêmes, avec des liens écrits"),
            "liens-et-verificateur": ("The same, with links and the `memoire` checks", "Les mêmes, avec les liens et les contrôles de `memoire`")}
    de = "sur" if fr else "of"
    L = ["| Méthode | Conversations vérifiables | Textes laissés faux |" if fr
         else "| Method | Conversations you can check | Texts left false |", "| --- | --- | --- |"]
    for c, nom in noms.items():
        S = [r for r in R if r["cas"] == c]
        L.append(f"| {nom[fr]} | {len(S)} | {sum(int(r['restes_faux']) for r in S)} {de} {sum(int(r['textes_faux']) for r in S)} |")
    return L


def version(dossier):
    return lambda langue: [(ICI / dossier / "version.txt").read_text("utf-8").strip().split("\n")[langue == "fr"]]


def main():
    fabriques, erreurs = {"recherche": recherche, "statuts": statuts, "fautes": fautes, "mise-a-jour": mise_a_jour, "essai-commun": essai_commun, "essai-commun/modeles": essai_commun_modeles, "liens": liens, "version-recherche": version("recherche"), "version-statuts": version("statuts")}, []
    for f in sorted(ICI.glob("*/campagne.toml")):
        c = Campagne(f.parent)
        erreurs += c.erreurs
        fabriques[f.parent.name] = c.tableau
        fabriques[f.parent.name + "/modeles"] = c.modeles
    if erreurs:
        sys.exit("\n".join(erreurs))
    perimes = []
    for langue, page in PAGES.items():
        avant = page.read_text("utf-8")
        cites = set()
        def remplacer(m):
            cites.add(m[1])
            if m[1] not in fabriques:
                sys.exit(f"{page.name} : tableau inconnu {m[1]}")
            return f"<!-- tableau {m[1]} -->\n" + "\n".join(fabriques[m[1]](langue)) + "\n<!-- fin -->"
        apres = re.sub(r"<!-- tableau (\S+) -->\n.*?<!-- fin -->", remplacer, avant, flags=re.S)
        for nom in fabriques:
            if nom not in cites:
                print(f"{page.name} : tableau {nom} non cité")
        if apres != avant:
            perimes.append(page.name)
            if "--verifier" not in sys.argv:
                page.write_text(apres, "utf-8", newline="\n")
    if perimes and "--verifier" in sys.argv:
        sys.exit("tableaux périmés, lance `python3 tableaux.py` : " + ", ".join(perimes))
    print("récrit : " + ", ".join(perimes) if perimes else "rien à changer")


if __name__ == "__main__":
    main()
