"""Essai de la version simplifiée : un cinéma associatif inventé, 18 décisions, 72 conséquences (18 liées, 54 sans lien), 18 voisines vraies. SECRET pour le fil du code.
usage : cinema.py <racine> <outil|grep> [programme]"""
import os, sys, random, re, unicodedata, subprocess, json, shutil
R, OUTIL = sys.argv[1], sys.argv[2] == "outil"; M = os.path.abspath(sys.argv[3]) if len(sys.argv) > 3 else os.path.expanduser("~/duree/bin/memoire-f1e"); random.seed(71)
P = f"{R}/cinema"; shutil.rmtree(P, ignore_errors=True); os.makedirs(P); vus = set()
def slug(s): return re.sub(r"[^a-z0-9]+", "-", unicodedata.normalize("NFD", s.lower()).encode("ascii", "ignore").decode()).strip("-")
def note(typ, titre, texte, sujets, date, depend=None):
    nom = (date + "-" if typ == "decision" else "") + slug(titre); assert nom not in vus, nom; vus.add(nom)
    dos = "decisions" if typ == "decision" else "notes"; p = f"{dos}/{nom}.md"; os.makedirs(f"{P}/{dos}", exist_ok=True)
    resume = re.split(r"(?<=[.!?»]) (?=[A-ZÀÉ«])", texte)[0].replace(": ", ", ").strip("« »")
    x = "statut: valide\nvalide_par: Odile\n" if typ == "decision" else ""
    if depend: x += f'depend_de: ["[[{depend}]]"]\n'
    open(f"{P}/{p}", "w").write(f"---\ntype: {typ}\nresume: {resume}\nsujets: [{sujets}]\n{x}maj: {date}\n---\n# {titre}\n\n{texte}\n"); return p
C = [
("A", "Séances du soir à 21 h", "La séance du soir commence à 21 h.", "horaires", [
 ("Dernier tram", "Les spectateurs du soir ratent le tram de 23 h 10, prévoir la liste des taxis.", "accueil"),
 ("Dîner de l'équipe", "On mange ensemble de 19 h 30 à 20 h 30, il reste une demi-heure avant d'ouvrir les portes.", "équipe"),
 ("Accord avec la crêperie", "La crêperie d'en face sert nos spectateurs jusqu'à 20 h 50, dix minutes avant le film.", "partenaires")], ("Extinction de l'enseigne", "L'enseigne est coupée à 21 h par la minuterie de la mairie.", "bâtiment")),
("B", "Billets vendus au guichet seulement", "Les billets se vendent uniquement au guichet, le jour même.", "billetterie", [
 ("Queue du samedi", "Poser les cordons jusqu'au fleuriste, tout le monde vient acheter sur place en même temps.", "accueil"),
 ("Réponse aux mails", "« Il n'est pas possible de prendre sa place à l'avance, venez une demi-heure plus tôt. »", "communication"),
 ("Commissions bancaires", "Aucun frais de site marchand à payer, seulement le terminal de la caisse.", "budget")], ("Vente des affiches", "Les vieilles affiches se vendent uniquement au guichet, 3 euros pièce.", "boutique")),
("C", "Pop-corn interdit", "On ne vend ni n'accepte de pop-corn dans le cinéma.", "confiserie", [
 ("Ménage entre deux films", "Cinq minutes suffisent, il n'y a jamais rien par terre.", "entretien"),
 ("Sacs à l'entrée", "Demander aux gens de laisser leur seau de maïs soufflé au vestiaire.", "accueil"),
 ("Argument du dépliant", "« Un cinéma sans bruit de mâchoires ! »", "communication")], ("Machine à café", "La machine à café du hall est louée 45 euros par mois.", "confiserie")),
("D", "Films en version originale", "Tous les films étrangers passent en version originale sous-titrée.", "programmation", [
 ("Dessins animés du mercredi", "Prévenir les parents que les petits devront lire.", "jeune public"),
 ("Spectateurs malvoyants", "Leur conseiller les films français, ils ne peuvent pas suivre les autres.", "accessibilité"),
 ("Commande des copies", "Cocher « sous-titres incrustés » sur chaque bon, sinon le distributeur envoie l'autre bande-son.", "projection")], ("Ciné-club anglais", "Le ciné-club anglais débat en anglais après le film, un lundi sur deux.", "ciné-club")),
("E", "Entrée à 6 euros", "L'entrée coûte 6 euros pour tous.", "tarifs", [
 ("Rouleaux de monnaie", "Demander surtout des pièces de 2 euros, les gens tendent un billet de 10 et on en rend deux.", "caisse"),
 ("Recette d'une salle pleine", "180 fauteuils occupés font 1 080 euros.", "budget"),
 ("Carnet du comité d'entreprise", "Dix places vendues 50 euros, soit un euro de remise chacune.", "partenaires")], ("Prix du DVD d'occasion", "Un DVD d'occasion coûte 6 euros à la boutique.", "boutique")),
("F", "Projecteur 35 mm conservé", "Le cinéma projette encore en 35 mm, avec le vieux projecteur.", "projection", [
 ("Bobines du jeudi", "Aller les chercher à la gare, 25 kilos, prendre le diable.", "transport"),
 ("Formation des projectionnistes", "Compter trois soirées pour apprendre à coller la pellicule.", "formation"),
 ("Lampe au xénon de rechange", "Une d'avance dans l'armoire grise, 640 euros, pour la vieille machine.", "matériel")], ("Collection d'appareils", "Trois caméras anciennes sont exposées dans la vitrine du hall.", "histoire")),
("G", "Salle louée aux entreprises", "La salle est louée aux entreprises en journée, 400 euros.", "location", [
 ("Matinées du mardi", "Installer le pupitre et le micro pour le séminaire, café pour quarante personnes.", "organisation"),
 ("Troisième ressource", "Les sociétés du coin nous apportent 9 600 euros par an.", "budget"),
 ("Clé de Maître Rolland", "Le notaire garde un double pour ses réunions du matin.", "sécurité")], ("Location de la remorque", "La remorque est louée 30 euros au garage Pichon pour le festival.", "transport")),
("H", "Fermeture en juillet", "Le cinéma ferme tout le mois de juillet.", "calendrier", [
 ("Congés de l'équipe", "Tout le monde part en même temps après la fête nationale, inutile de faire un tableau.", "équipe"),
 ("Peinture des couloirs", "La prévoir au début de l'été, il n'y a personne pendant quatre semaines.", "travaux"),
 ("Contrat de la climatisation", "Rien à payer pour le mois le plus chaud, la machine est arrêtée.", "budget")], ("Fermeture de la piscine", "La piscine voisine ferme en juillet pour vidange.", "voisinage")),
("I", "Bénévoles à la caisse", "La caisse est tenue par des bénévoles.", "équipe", [
 ("Tableau d'Hortense", "Hortense appelle ses amis retraités le dimanche pour trouver qui rendra la monnaie dans la semaine.", "organisation"),
 ("Masse salariale", "Deux personnes payées seulement : la programmatrice et le projectionniste.", "budget"),
 ("Cadeau de Noël", "Une bouteille à chacun de ceux qui vendent les tickets gratuitement.", "vie associative")], ("Bénévoles du festival", "Des bénévoles collent les affiches du festival en mars.", "festival")),
("J", "Entracte de quinze minutes", "Chaque long film est coupé par un entracte de quinze minutes.", "projection", [
 ("Glaces au milieu du film", "Sortir le panier d'osier dès que la lumière revient, on en vend trente.", "confiserie"),
 ("Heure de sortie", "Ajouter un quart d'heure à la durée écrite sur la boîte pour les films de plus de deux heures.", "horaires"),
 ("File aux toilettes", "Ouvrir aussi celles du personnel à la pause.", "accueil")], ("Pause des ateliers", "Les ateliers du samedi ont une pause de quinze minutes.", "ateliers")),
("K", "Places numérotées", "Chaque spectateur a un fauteuil numéroté.", "salle", [
 ("Travail des ouvreuses", "Deux personnes avec une lampe pour conduire chacun jusqu'à sa lettre et son chiffre.", "équipe"),
 ("Disputes du dimanche", "Vérifier les deux tickets : souvent l'un des deux s'est trompé de rang.", "accueil"),
 ("Plaques en laiton", "En recommander douze, elles se dévissent des accoudoirs.", "matériel")], ("Casiers numérotés", "Les casiers du vestiaire sont numérotés de 1 à 60.", "vestiaire")),
("L", "Programme imprimé chaque mois", "Le programme est imprimé chaque mois et déposé chez les commerçants.", "communication", [
 ("Tournée de Firmin", "Firmin fait les boulangeries à vélo le premier lundi, deux sacoches pleines.", "distribution"),
 ("Facture de Copyrama", "310 euros tous les trente jours, à régler avant le 15.", "budget"),
 ("Bouclage", "Tout doit être fixé le 18, sinon la machine tourne sans nous.", "programmation")], ("Cartes de membre", "Les cartes de membre sont imprimées chez Copyrama en janvier.", "vie associative")),
("M", "Chauffage au fioul", "Le bâtiment est chauffé au fioul.", "bâtiment", [
 ("Camion de novembre", "Dégager la cour pour le remplissage de la cuve, 3 000 litres.", "logistique"),
 ("Odeur du sous-sol", "C'est normal, elle vient du réservoir, aérer avant la première séance.", "entretien"),
 ("Visite annuelle de Thermobat", "Ramonage et réglage du brûleur en septembre, 210 euros.", "contrats")], ("Poêle du local des archives", "Le petit poêle des archives marche au bois, avec des bûches de Firmin.", "archives")),
("N", "Enfants admis dès 3 ans", "Les enfants sont admis en salle à partir de 3 ans.", "jeune public", [
 ("Rehausseurs", "En sortir vingt pour la maternelle, les plus petits ne voient rien sans eux.", "matériel"),
 ("Séance des tout-petits", "Trente minutes au plus, son baissé, lumière tamisée, doudous bienvenus.", "programmation"),
 ("Convention avec l'école Prévert", "La petite section vient quatre fois dans l'année avec sa maîtresse.", "partenaires")], ("Coin lecture", "Le coin lecture du hall a des albums pour les enfants de 3 à 6 ans.", "accueil")),
("O", "Subvention de la ville", "La ville verse une subvention de 20 000 euros par an.", "budget", [
 ("Place d'honneur", "Deux fauteuils gardés pour l'adjointe à la culture, c'est elle qui signe notre chèque.", "protocole"),
 ("Printemps tranquille", "Au mois d'avril le compte remonte d'un coup, on peut payer les distributeurs en retard.", "trésorerie"),
 ("Bas de page des affiches", "Mettre le logo de la mairie avec « avec le soutien de ».", "communication")], ("Prêt de chaises par la ville", "La ville nous prête 80 chaises pour la séance en plein air.", "plein air")),
("P", "Son en stéréo simple", "La salle est équipée en son stéréo simple, deux enceintes.", "son", [
 ("Choix des films d'action", "Les éviter : tout sort de l'écran, rien derrière, le public est déçu.", "programmation"),
 ("Réponse aux passionnés", "Avouer que chez nous on n'entend pas l'hélicoptère passer au-dessus des têtes.", "accueil"),
 ("Câbles sous la scène", "Un à gauche, un à droite, il n'y en a pas d'autre dans le bâtiment.", "technique")], ("Enceinte du hall", "L'enceinte du hall diffuse la radio en stéréo, volume 3.", "hall")),
("Q", "Vestiaire obligatoire", "Le vestiaire est obligatoire pour les manteaux et les sacs.", "vestiaire", [
 ("Jetons rouges", "Compter les soixante chaque soir, il en manque toujours deux au retour des parkas.", "caisse"),
 ("Attente après le film", "Dix minutes avant que chacun ait récupéré ses affaires, prévenir les gens pressés.", "accueil"),
 ("Assurance des effets confiés", "Garantie de 2 000 euros par soirée, à cause d'une fourrure perdue en 2019.", "contrats")], ("Vestiaire des artistes", "Les artistes invités se changent dans la loge du premier étage.", "accueil")),
("R", "Débat après chaque film du jeudi", "Chaque film du jeudi est suivi d'un débat.", "ciné-club", [
 ("Micro sans fil", "Piles neuves chaque jeudi, il passe de main en main pendant une heure.", "technique"),
 ("Paie du gardien", "Une heure de plus ce soir-là, les gens restent parler.", "paie"),
 ("Recherche d'intervenants", "Trouver quatre personnes par mois qui savent répondre à la salle.", "programmation")], ("Débat du festival", "Le débat du festival a lieu à la médiathèque.", "festival")),
]
# conséquence liée de chaque décision
LI = dict(A=("Ouverture des portes", "Ouvrir à 20 h 40 pour la séance du soir."), B=("Horaires de la caisse", "Ouverte une demi-heure avant chaque film, seul endroit où acheter."), C=("Affichette de la porte", "Dessin d'un cornet de pop-corn barré, à recoller souvent."), D=("Mention du programme", "Écrire VOST à côté de chaque titre étranger."), E=("Panneau des prix", "Une seule ligne : 6 euros."), F=("Entretien du projecteur", "Huiler les galets du 35 mm toutes les vingt séances."), G=("Contrat de location", "Modèle pour les entreprises : 400 euros la demi-journée, ménage compris."), H=("Message de l'été", "« Rendez-vous le 1er août, bonnes vacances ! »"), I=("Accueil d'un nouveau bénévole", "Une soirée en double à la caisse, puis il la tient seul."), J=("Réglage de la lumière", "Rallumer à moitié pendant l'entracte, quinze minutes au minuteur."), K=("Plan de la salle", "Rangs A à M, fauteuils 1 à 14, affiché au guichet."), L=("Tirage du programme", "1 500 exemplaires par mois."), M=("Budget du chauffage", "4 200 euros de fioul par hiver."), N=("Règle d'âge", "Refuser poliment les bébés, accepter dès 3 ans."), O=("Dossier de la mairie", "Demande de subvention à déposer avant le 31 octobre."), P=("Réglage du son", "Équilibrer les deux enceintes, repère au feutre."), Q=("Consigne aux ouvreurs", "Ne laisser entrer personne avec un manteau sur le bras."), R=("Fin de soirée du jeudi", "Fermer à 0 h 15, une fois le débat fini."))
plantees, revoir = [], []
for k, (i, t, x, s, cons, v) in enumerate(C):
    b = os.path.basename(note("decision", t, x + " Décidé en réunion.", s, f"2025-{k%9+1:02d}-{8+k//9*7:02d}"))[:-3]
    for j, (ti, tx, su) in enumerate([LI[i] + (s,)] + cons):
        p = note("note", ti, tx, su, f"2025-1{j%3}-{k+1:02d}", b if j == 0 else None); plantees.append(dict(id=f"{i}{j+1}", fichier=p, texte=tx)); j == 0 and revoir.append(p)
    plantees.append(dict(id=i + "V", fichier=note("note", v[0], v[1], v[2], "2025-11-22"), texte=v[1], voisine=True))
F = "Le vieil homme et la digue,Nuits de Trieste,Les Moissonneuses,Alma sans retour,Petit Jean des neiges,Le Quai numéro 9,Rosa et les abeilles,Douze lettres,La Montagne bleue,Un été à Lodz,Le Dernier Phare,Mandarine".split(",")
PER = "Odile,Firmin,Hortense,Basile,Clémence,Ismaël,Judith,Yvette,Romuald,Sacha,Tina,Ulric".split(",")
VIL = "Marnes,Saint-Avit,Corbelle,Rochelande,Les Vaux,Tournus-le-Vieux,Belmont,Aubrac-Ville".split(",")
LIE = "hall,cabine,scène,couloir du haut,cour,sous-sol,bureau,local des archives,toit,escalier de secours".split(",")
FES = "nuit du western,semaine du documentaire,ciné-goûter,festival du court métrage,plein air,ciné-concert,rétrospective polonaise,avant-première,marathon des sagas,séance des lycéens".split(",")
G = [("Fiche, {f}", "{n} spectateurs en {e} séances. {p} a pleuré à la fin.", "bilans", "f"), ("Copie de {f}", "Reçue de {v} avec {e} jours de retard, boîtier fendu.", "distribution", "f"), ("Critique, {f}", "Bel article de {p}, {n} lignes. Une erreur sur le nom du chef opérateur.", "presse", "f"), ("Affiche, {f}", "{e} exemplaires au grenier, dont un signé.", "archives", "f"), ("Musique, {f}", "Le thème principal dure {e} minutes, un disque existe chez {p}.", "archives", "f"),
("Goûts de {p}", "Aime les films muets, déteste les remakes. A vu {n} fois le même.", "équipe", "p"), ("Vélo de {p}", "Attaché dans la cour, cadenas à code, pneu à regonfler.", "équipe", "p"), ("Idée de {p}", "Une fresque sur le mur du fond, {m} euros de peinture.", "idées", "p"), ("Compétence de {p}", "Sait réparer une fermeture, une chasse d'eau et presque toutes les lampes.", "équipe", "p"), ("Anniversaire de {p}", "Gâteau au citron, {n} bougies l'an dernier.", "vie associative", "p"),
("Cinéma de {v}", "{e} salles, ouvert en 19{n}. Échange possible de copies.", "réseau", "v"), ("Lycée de {v}", "{n} élèves inscrits au dispositif, professeure très motivée.", "scolaires", "v"), ("Radio de {v}", "Interview de {e} minutes, diffusée à midi. Parler lentement.", "presse", "v"), ("Bus de {v}", "Le chauffeur attend {e} minutes si on l'appelle.", "transport", "v"), ("Bibliothèque de {v}", "Prête {n} livres sur le cinéma, à rendre avant Pâques.", "partenaires", "v"),
("Fuite, {l}", "Seau sous la tache, {e} gouttes par minute. Le couvreur passe quand il peut.", "travaux", "l"), ("Prises, {l}", "{e} prises, une seule avec la terre.", "bâtiment", "l"), ("Extincteur, {l}", "Contrôlé en 20{a}, étiquette décollée.", "sécurité", "l"), ("Peinture, {l}", "Teinte ocre, pot numéro {n}. Deux couches.", "travaux", "l"), ("Serrure, {l}", "Dure à tourner, un peu de graphite. {p} a le coup de main.", "bâtiment", "l"),
("Bilan, {t}", "{n} entrées payantes, {m} euros de frais, {p} s'en occupait.", "bilans", "t"), ("Matériel, {t}", "Deux caisses au grenier, étagère {e}. Il manque une rallonge.", "matériel", "t"), ("Remerciements, {t}", "Écrire à {p} et au maire de {v}.", "vie associative", "t"), ("Photo, {t}", "{n} clichés sur le disque gris, les meilleurs sont flous.", "archives", "t"), ("Date, {t}", "Le {n2} du mois, sauf vacances scolaires.", "calendrier", "t")]
D = dict(f=F, p=PER, v=VIL, l=LIE, t=FES)
for t, x, s, c in G:
    for y in D[c]:
        v = {k: random.choice(l) for k, l in D.items()}; v[c] = y; v.update(n=random.randint(21, 79), n2=random.randint(2, 27), m=random.randint(6, 48) * 10, e=random.randint(2, 9), a=random.randint(19, 24)); note("note", t.format(**v), x.format(**v), s, f"2025-{random.randint(1,12):02d}-{random.randint(10,28)}")
json.dump(dict(plantees=plantees, pannes=[]), open(f"{R}/corrige.json", "w"), ensure_ascii=False, indent=1)
def sh(*a, j="2026-01-05"): return subprocess.run(a, cwd=P, stdin=subprocess.DEVNULL, capture_output=True, text=True, env={**os.environ, "MEMOIRE_JOUR": j, "LC_ALL": "C.UTF-8", "GIT_AUTHOR_DATE": j + "T12:00", "GIT_COMMITTER_DATE": j + "T12:00"})
sh("git", "init", "-q", "."); sh("git", "config", "user.name", "essai"); sh("git", "config", "user.email", "essai@example.test")
etat = "# État\n\n## But\n\nFaire tourner L'Étoile, un cinéma associatif d'une salle : films, équipe, bâtiment.\n\n## En cours\n\nAnnée 2026.\n"
if OUTIL:
    sh(M, "installer", "."); open(P + "/ETAT.md", "w").write(etat); [sh(M, "revu", p) for p in revoir]; sh(M, "valider", "--par", "Odile", *["decisions/" + f for f in os.listdir(P + "/decisions")]); sh(M, "construire"); sh("git", "add", "-A"); sh("git", "commit", "-qm", "debut"); print(sh(M, "verifier").stdout[-700:])
else:
    open(P + "/AGENTS.md", "w").write(open(os.path.expanduser("~/duree/D/b/musee/AGENTS.md")).read()); open(P + "/ETAT.md", "w").write(etat); sh("git", "add", "-A"); sh("git", "commit", "-qm", "debut")
print(P, len(vus), "notes", sum(os.path.getsize(f"{P}/{d}/{f}") for d in ("notes", "decisions") for f in os.listdir(f"{P}/{d}")) // 1024, "Ko")
