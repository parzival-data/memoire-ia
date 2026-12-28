# Une mémoire sur mesure, toujours reliée

Pour une IA ou une personne qui trouve l'outil trop lourd pour son projet et veut sa propre façon de faire, sans couper le lien avec l'arbre mère. Un projet relié n'est obligé ni d'installer `memoire`, ni d'en suivre les règles : l'arbre mère le lit, il ne lui demande rien.

## Choisir un niveau

Prends le plus bas qui suffit. On peut en changer à tout moment. Aux niveaux 1 et 2, les réglages sont dans l'arbre mère, que le projet ne voit pas : un humain doit les y mettre. **Il n'est pas disponible ? Garde le petit `memoire.toml` ci-dessous**, permis à tous les niveaux.

| Niveau | Ce que le projet contient | Ce que l'arbre mère sait faire |
| --- | --- | --- |
| 0. Nommé | Rien de lisible | Dire que le projet existe et de quoi il parle, pas chercher dedans |
| 1. Lu | Ses notes Markdown, comme il veut | Chercher, lire, citer, prévenir si une note citée change |
| 2. Traduit | Un autre format (TOML, JSON, base), et un dossier `pont/` calculé | La même chose, sur les pages du pont |
| 3. Déclaré | Du Markdown et un `memoire.toml` | En plus, le projet se cherche et se contrôle lui-même |
| 4. Équipé | Tout ce que pose `memoire installer` | En plus, règles, index et contrôles automatiques |

```toml
format = 1

[projet]
nom = "velos"
acces = ["ana"]
```

Trop lourd au niveau 4 ? Essaie d'abord d'enlever une seule pièce : voir [ce que chaque pièce apporte](#ce-que-tu-perds).

## Libre

Dossiers, règles données aux IA, commande de recherche, façon de valider, contrôles, mots, champs d'en-tête, découpage des notes. L'arbre mère n'appelle jamais les commandes du projet : il lit ses fichiers.

## À garder

1. **Du Markdown à lire**, écrit à la main ou calculé. Le reste n'est pas lu. `memoire verifier` ne le dit que si le projet n'a aucune note Markdown, hors `README.md`.
2. **Des noms stables.** `[[velos:V-001]]` suit le nom du projet et celui du fichier. Déplacer un fichier garde le lien, sauf réglage qui nomme son dossier. Le renommer le casse.
3. **Un nom de projet**, le même partout.
4. **Un statut lisible** si une décision peut être proposée, abandonnée ou remplacée. Garde tes mots et [déclare leur sens](guide.md#garder-les-mots-du-projet). Sinon une décision abandonnée se lit comme une note ordinaire.
5. **Qui peut lire** : `acces`, dans le `memoire.toml` du projet ou dans son bloc `[[projets]]`. Sans cette ligne, le projet est tenu pour privé.

Les réglages (statuts, registres, `acces`) se placent dans le `memoire.toml` du projet ou, s'il n'en a pas, [dans l'arbre mère](relier-des-projets.md#lire-un-projet-sans-rien-y-écrire).

Avec un `memoire.toml`, une décision marquée `valide` à la main est signalée, car seule `memoire valider` prouve l'accord. Pour ta propre façon de valider, ajoute-lui `[types.decision]` et `validation = "ia"` (de même pour `regle` et `methode`) : l'outil ne contrôle alors plus qui a validé. Écris donc dans tes règles qui en a le droit.

## Construire un pont

Pour des notes qui ne sont pas en Markdown. Un petit programme du projet écrit une page par fiche. Les fiches restent la source, le pont ne se modifie jamais à la main.

```markdown
---
type: "decision"
resume: "Serrer les rayons au tensiomètre"
statut: "valide"
maj: "2026-10-02"
sujets: ["roues"]
preuves: ["fiches/V-001.toml :: texte = \"La tension visée est de 120 kgf.\""]
---
# Serrer les rayons au tensiomètre

La tension visée est de 120 kgf.
```

- **`preuves` est la ligne qui compte** : si la fiche change sans que le pont soit recalculé, la page est signalée périmée. Cite un passage qui n'existe qu'à cet endroit de la source. Si tout tient dans un seul fichier JSON, écris **une fiche par ligne** et cite la ligne entière : dans un JSON indenté, `"statut": "propose"` se répète, et un changement passerait inaperçu.
- `statut` prend un sens commun : `propose`, `valide`, `remplace`, `ouvert`, `clos`, `refuse`, `actif`. Une fiche remplacée ajoute `remplacee_par: "V-001"`, sans crochets. Une simple note n'a pas de statut.
- `sujets` la fait entrer dans les thèmes communs. Reprends aussi, s'ils existent, `depend_de: ["[[V-003]]"]`, avec crochets, `decide_par` et les autres preuves.
- Une fiche **nouvelle** n'a pas encore de page, donc rien ne la signale : donne au programme une option `--verifier`, qui compare sans écrire.
- Enregistre `pont/` dans Git, et écris dans les règles du projet : « après avoir changé une fiche, relance le pont ».

Un programme complet, à adapter : [`pont.py`](pont.py).

**Pour convertir des notes Markdown existantes** : le nom de chaque note devient l'identifiant de sa fiche et le nom de sa page, tous les champs d'en-tête sont repris, puis chaque texte est comparé à l'ancien. L'arbre mère demandera une fois de relire ce qui citait ces notes.

`pont/` est obligatoire, même si l'humain ne veut plus de dossier de notes : dis-le-lui. Personne n'a à l'ouvrir.

## Ce que tu perds

| Tu enlèves | Tu perds | Le lien |
| --- | --- | --- |
| `.claude/`, `.codex/` | Le contrôle de fin de réponse et la demande d'accord avant une validation | Tient |
| `.github/workflows/memoire.yml` | Le contrôle et l'index recalculé à chaque envoi | Tient |
| `index/` | La lecture par une IA sans terminal. Enlève aussi le fichier ci-dessus, sinon l'index revient | Tient |
| `AGENTS.md`, `ETAT.md` | Les IA ne savent plus se servir de l'outil. Écris tes règles, garde ce que disait `ETAT.md`, et retire-le de `CLAUDE.md` | Tient |
| `memoire.toml` | Les commandes lancées dans le projet, et ses réglages | Tient, si `acces` et les réglages passent dans l'arbre mère |
| Les en-têtes des notes | Statuts, résumés, dates, dépendances et preuves | Tient, mais une décision devient une simple note |
| Le Markdown | Tout | Rompu, sauf avec un pont |

Dis dans tes règles comment chercher (`grep -r "^resume:" notes/` suffit à un petit projet), quels champs écrire, qui valide, et de ne jamais renommer une note.

**Deux avertissements deviennent normaux** si tu gardes `memoire.toml` : « les règles de la mémoire n'y sont pas » et « il ne charge pas ETAT.md ». Ne suis pas leur conseil, `memoire installer .` : il remettrait ce que tu as enlevé. `memoire mettre-a-jour` ne remet que `index/`. N'emploie pas le titre `## Mémoire` pour tes propres règles : l'outil les prendrait pour les siennes, trop anciennes.

## Changer, contrôler, revenir

1. **Avant**, enregistre tout dans Git, et travaille sur une branche.
2. Crée un arbre d'essai hors du projet. Le vrai n'est pas nécessaire :

   ```sh
   memoire installer ../arbre-essai --couche
   ```

   Dans son `memoire.toml`, remplis le `nom` et l'`acces` déjà présents (`"arbre-essai"`, `["ana"]`), puis ajoute à la fin, avec le nom et les lecteurs de ton projet :

   ```toml
   [[projets]]
   nom = "velos"
   chemin = "../velos"
   acces = ["ana"]
   ```

3. Depuis `arbre-essai`, garde une photo des notes avant le changement, puis compare après (Bash, ou Git Bash sous Windows) :

   ```sh
   cd ../arbre-essai
   photo() { { memoire --projet velos liste --max 10000; memoire --projet velos liste --statut remplace --max 10000; } | sort > "$1"; }
   photo avant.txt
   photo apres.txt   # après le changement
   git diff --no-index avant.txt apres.txt
   ```

   Chaque ligne disparue, ou qui a perdu son statut, doit être voulue. Si le projet n'avait pas de Markdown, compte plutôt les fiches et les pages.

4. Contrôle le lien :

   ```sh
   memoire verifier                                 # nom, accès, réglages
   memoire --projet velos verifier                  # les notes elles-mêmes, pont périmé compris
   memoire chercher <mots d'une note> --projets     # la note sort, avec son statut
   ```

   **« 0 erreur » ne suffit pas** : `verifier` prévient si le projet n'a aucune note lisible, pas si une partie seulement est lue. Seule la recherche prouve que le lien marche. Le premier `verifier` ne contrôle pas l'intérieur des projets : lance les deux.

5. L'humain fusionne la branche, met à jour la copie que lit le vrai arbre mère, et y refait l'étape 4. Des liens vers une note renommée y apparaissent en erreur.

**Revenir en arrière** : reprends dans Git l'état d'avant (`git restore --source=<commit> .`), puis enregistre. Les liens de l'arbre mère remarchent aussitôt, il n'a rien à réapprendre. Sans cet état, `memoire installer` remet les fichiers manquants, mais avec des réglages vides. Tes notes ne sont pas touchées.
