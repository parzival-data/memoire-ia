# Règles pour toute IA

## Mémoire

Ce dépôt contient la mémoire du projet : des notes Markdown, une par sujet. Ne lis pas tout.

1. Au début : `ETAT.md`, rien d'autre.
2. Pour trouver : `memoire chercher <2 à 4 mots-clés>`, pas une phrase entière. Rien d'utile ? Reformule une ou deux fois avant de conclure.
3. Pour lire : `memoire fiche <note>` (statut, liens, plan), puis `memoire lire <note>` ou `memoire lire <note>#<section>`.
4. Sans terminal, ou si la commande `memoire` n'existe pas : ouvre `index/accueil.md` et descends par thème, ou `index/lexique.md` si tu connais le nom.

Accents illisibles sous PowerShell : lance d'abord `[Console]::OutputEncoding = [Text.Encoding]::UTF8`.

Un `⚠` signale une note douteuse. Vérifie-la à la source avant d'affirmer quoi que ce soit.

### Écrire

- **Pendant le travail**, dès qu'une décision, un fait durable ou un piège apparaît. Pas en bloc à la fin.
- **À garder** : ce qui resservira et ne se retrouve pas dans le code. Dans le doute, demande en une phrase.
- **Un fait, un seul endroit.** Cherche d'abord. Complète la note existante, ailleurs mets un lien `[[note]]`.
- **Avant de fusionner deux notes proches**, vérifie que l'une ne corrige pas l'autre. Si c'est le cas, garde la plus récente et dis-le.
- **Une source ne compte qu'une fois.** Plusieurs textes qui citent la même étude forment une seule preuve : cite l'étude.
- **Créer** : `memoire nouveau <type> <titre> --resume "…"`. Types : `decision`, `regle`, `question`, `methode`, `note`. Ajoute `sujets: [un, deux]` avec des mots déjà employés dans le projet.
- **Modifier** : change aussi `maj`, puis lance `memoire impact <note>`. Relis chaque note listée, corrige-la si besoin, puis `memoire revu <note>`. Même chose avant de toucher à un fichier de code : `memoire impact <fichier>`.
- `relu_avec` et `texte_valide` appartiennent au programme.
- **Registre en tableau** (`[[objets]]` dans `memoire.toml`) : `D-012` s'emploie comme une note, avec son propre statut. Exemple : `depend_de: ["[[registre|D-012]]"]`. De même, `[[suites#Théorème 2.4]]` vise un seul passage.
- `ETAT.md` se réécrit, il ne s'allonge pas.
- Jamais de mot de passe, de clé ni de donnée personnelle inutile.

### Méthodes

Une méthode applique des connaissances à un besoin précis. Avant une tâche courante : `memoire chercher <tâche> --type methode`. Chaque méthode dit comment contrôler son résultat : fais ce contrôle. Si tu as trouvé mieux, propose la correction dans la méthode.

### Décisions, règles et méthodes

Tu les écris avec `statut: propose`. Seul un humain les valide : ne lance `memoire valider` que s'il vient de te le demander pour cette note. Une décision ne se modifie pas : on en crée une nouvelle avec `remplace: ["[[ancienne]]"]`.

### Contradiction

Continue avec l'hypothèse la plus sûre, puis signale-la en fin de réponse avec les deux sources. Si elle reste ouverte, ajoute `contredit: ["[[autre-note]]"]`.

### Avant de livrer

`memoire verifier` doit finir sans erreur. Ne modifie jamais `index/` : il est calculé.
