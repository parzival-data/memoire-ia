# Règles pour toute IA

## Mémoire

Ce dépôt contient la mémoire du projet : des notes Markdown, une par sujet. Ne lis pas tout.

1. Au début : `ETAT.md`, rien d'autre.
2. Pour trouver : `memoire chercher <2 à 4 mots-clés>`. « Résultat faible » ou rien d'utile ? Reformule (terme technique, sujet affiché, `TVA ou taxes`) avant de conclure.
3. Pour lire : `memoire fiche <note>` (statut, liens, plan), puis `memoire lire <note>#<section>`, ou `<note>:<ligne>` pour un seul passage.
4. Question large (bilan, stratégie) : `memoire vue [sujet]`.
5. Code : `memoire code [dossier, fichier ou fonction]` dit ce qui s'en sert et les notes liées. Vérifie un lien « peut-être ».
6. Sans la commande `memoire` : ouvre `index/accueil.md`. Avant d'écrire, lis `index/sans-terminal.md`.

Accents illisibles sous PowerShell : lance d'abord `[Console]::OutputEncoding = [Text.Encoding]::UTF8`.

Un `⚠` signale une note douteuse. Vérifie-la à la source avant d'affirmer quoi que ce soit.

### Écrire

- **Pendant le travail**, dès qu'une décision, un fait durable ou un piège apparaît.
- **À garder** : ce qui resservira et ne se retrouve pas dans le code.
- **Un fait, un seul endroit.** Complète la note existante, ailleurs mets un lien `[[note]]`.
- **Avant de fusionner deux notes proches** : si l'une corrige l'autre, garde la plus récente et dis-le.
- **Une source ne compte qu'une fois** : cite l'étude, pas les textes qui la citent.
- **Créer**, en une seule commande : `memoire nouveau <type> <titre> --resume "…" --sujets un,deux --texte "…"` (et `--depend-de <note>`, `--remplace <note>`). Types : `decision`, `regle`, `question`, `methode`, `note`. Sujets : des mots déjà employés dans le projet.
- **Modifier** : lance ensuite `memoire impact <note>`. Relis chaque note listée, corrige-la si besoin, puis `memoire revu <notes>`. Même chose avant de toucher à un fichier de code : `memoire impact <fichier>`.
- **Prouver** par le code : `preuves: ["src/prix.py#total"]` suit une fonction, `"fichier :: passage"` suit un texte exact.
- **Un essai raté se garde**, avec `statut: refuse` et la raison.
- `relu_avec` et `texte_valide` appartiennent au programme, qui tient aussi `maj`.
- **Registre en tableau** (`[[objets]]` dans `memoire.toml`) : `D-012` s'emploie comme une note, avec son statut : `[[registre|D-012]]`. `[[suites#Théorème 2.4]]` vise un seul passage.
- `ETAT.md` se réécrit, il ne s'allonge pas.
- Jamais de mot de passe, de clé ni de donnée personnelle inutile.

### Méthodes

Avant une tâche courante : `memoire chercher <tâche> --type methode`. Fais le contrôle que la méthode demande. Si tu as trouvé mieux, propose de la corriger.

### Décisions, règles et méthodes

**L'humain fixe une règle ou fait un choix, même au passage ?** Crée la note tout de suite, sans demander. L'outil liste les textes du même sujet : en fin de réponse, propose en une fois le nouveau texte de ceux qui deviennent faux.

Tu les écris avec `statut: propose`. Seul un humain les valide : ne lance `memoire valider` que s'il vient de te le demander pour cette note. Une décision ne se modifie pas : on en crée une nouvelle avec `remplace: ["[[ancienne]]"]`, ou `"[[ancienne#Section]]"` si le reste tient encore.

Décision déjà prise par l'humain, reprise d'une ancienne mémoire : `statut: propose`, `decide_par: <nom>` et sa source dans `preuves`. Elle s'applique, il la confirmera.

### Contradiction

Continue avec l'hypothèse la plus sûre, puis signale-la en fin de réponse avec les deux sources. Si elle reste ouverte, ajoute `contredit: ["[[autre-note]]"]`.

### Avant de livrer

`memoire verifier` doit finir sans erreur. Ne modifie jamais `index/` : il est calculé, sur `main` par GitHub, ailleurs par `memoire construire`.
