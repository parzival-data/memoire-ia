# Règles pour toute IA

## Mémoire

Ce dépôt contient la mémoire du projet : des notes Markdown, une par sujet. Ne lis pas tout.

1. Au début : `ETAT.md`, rien d'autre.
2. Pour trouver : `memoire chercher <2 à 4 mots-clés>`, pas une phrase entière. « Résultat faible » ou rien d'utile ? Reformule avec d'autres mots (synonyme, terme technique, sujet affiché) avant de conclure.
3. Pour lire : `memoire fiche <note>` (statut, liens, plan), puis `memoire lire <note>#<section>`, ou `<note>:<ligne>` pour un seul passage.
4. Sans la commande `memoire` : ouvre `index/accueil.md`. Avant d'écrire, lis `index/sans-terminal.md`.

Accents illisibles sous PowerShell : lance d'abord `[Console]::OutputEncoding = [Text.Encoding]::UTF8`.

Un `⚠` signale une note douteuse. Vérifie-la à la source avant d'affirmer quoi que ce soit.

### Écrire

- **Pendant le travail**, dès qu'une décision, un fait durable ou un piège apparaît. Pas en bloc à la fin.
- **À garder** : ce qui resservira et ne se retrouve pas dans le code. Dans le doute, demande en une phrase.
- **Un fait, un seul endroit.** Cherche d'abord. Complète la note existante, ailleurs mets un lien `[[note]]`.
- **Avant de fusionner deux notes proches**, vérifie que l'une ne corrige pas l'autre. Si c'est le cas, garde la plus récente et dis-le.
- **Une source ne compte qu'une fois.** Plusieurs textes qui citent la même étude forment une seule preuve : cite l'étude.
- **Créer** : `memoire nouveau <type> <titre> --resume "…"`. Types : `decision`, `regle`, `question`, `methode`, `note`. Ajoute `sujets: [un, deux]` avec des mots déjà employés dans le projet.
- **Modifier** : lance ensuite `memoire impact <note>`. Relis chaque note listée, corrige-la si besoin, puis `memoire revu <note>`. Même chose avant de toucher à un fichier de code : `memoire impact <fichier>`.
- **Prouver** par le code : `preuves: ["src/prix.py#total"]` suit une fonction, `"fichier :: passage"` suit un texte exact.
- **Un essai raté se garde**, avec `statut: refuse` et la raison, pour ne pas le refaire.
- `relu_avec` et `texte_valide` appartiennent au programme, qui tient aussi `maj`.
- **Registre en tableau** (`[[objets]]` dans `memoire.toml`) : `D-012` s'emploie comme une note, avec son propre statut. Exemple : `depend_de: ["[[registre|D-012]]"]`. De même, `[[suites#Théorème 2.4]]` vise un seul passage.
- `ETAT.md` se réécrit, il ne s'allonge pas.
- Jamais de mot de passe, de clé ni de donnée personnelle inutile.

### Méthodes

Une méthode applique des connaissances à un besoin précis. Avant une tâche courante : `memoire chercher <tâche> --type methode`. Chaque méthode dit comment contrôler son résultat : fais ce contrôle. Si tu as trouvé mieux, propose la correction dans la méthode.

### Décisions, règles et méthodes

Tu les écris avec `statut: propose`. Seul un humain les valide : ne lance `memoire valider` que s'il vient de te le demander pour cette note. Une décision ne se modifie pas : on en crée une nouvelle avec `remplace: ["[[ancienne]]"]`, ou `"[[ancienne#Section]]"` si le reste tient encore.

Décision déjà prise par l'humain, reprise d'une ancienne mémoire : `statut: propose`, `decide_par: <nom>` et sa source dans `preuves`. Elle s'applique, il la confirmera.

### Contradiction

Continue avec l'hypothèse la plus sûre, puis signale-la en fin de réponse avec les deux sources. Si elle reste ouverte, ajoute `contredit: ["[[autre-note]]"]`.

### Avant de livrer

`memoire verifier` doit finir sans erreur. Ne modifie jamais `index/` : il est calculé, sur `main` par GitHub, ailleurs par `memoire construire`.

## Projets reliés

1. Pour savoir de quel projet on parle : `memoire ou <phrase>`. S'il en propose plusieurs, prends-les tous pour une demande globale, sinon demande lequel.
2. Pour chercher : `memoire chercher <mots> --projets`, ou `--theme <thème>`. Pour citer : `[[projet:note]]`.
3. **Pour travailler longtemps sur un projet partagé, propose d'ouvrir une conversation dans ce projet seul.** Tu n'y verras rien de privé.
4. **Tout écrit dans un projet situé plus bas attend l'accord de l'humain.** Dis d'abord ce que tu veux y mettre. Si une information vient d'ici, précise qu'elle est privée à l'origine.
5. **Un résumé est aussi privé que sa source la plus privée.** Un chiffre reformulé reste le même secret : il se range ici, pas plus bas.
6. Un projet ne cite jamais une couche située au-dessus de lui, même pour dire d'où vient une idée.

### Domaines et méthodes

Un domaine (graphisme, statistiques…) est une base de connaissances comme une autre, dans son propre dépôt. Pour l'appliquer à un projet :

1. Cherche dans le domaine, puis produis le résultat dans le projet, après accord. Il doit se suffire à lui-même : ses lecteurs ne verront pas le domaine.
2. Ici, garde la trace dans une note `methode` : `depend_de: ["[[domaine:note]]"]`, un lien vers le résultat `[[projet:note]]`, et comment le contrôler.
3. Si le domaine change, cette note est signalée « à revérifier ». Propose la mise à jour, ne touche pas au projet sans accord.

Deux projets suivent des consignes différentes ? Demande si c'est une préférence générale, une variante selon le contexte ou un choix abandonné, et note la réponse dans le domaine.
