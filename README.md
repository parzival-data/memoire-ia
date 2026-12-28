# memoire

Une mémoire en Markdown que toutes les IA peuvent lire et tenir à jour. Elle sert à deux choses :

1. **Dans un projet, ne plus tout relire.** L'IA trouve le bon passage pour quelques centaines de tokens, note ce qu'elle apprend et voit ce qui n'est peut-être plus vrai.
2. **Entre les projets, relier sans mélanger.** Chaque projet garde sa mémoire dans son dépôt. On pose d'autres dépôts au-dessus pour les relier, étage par étage, jusqu'à un arbre mère qui donne accès à tout.

```mermaid
flowchart TD
    M["Arbre mère<br/>toi seul"]
    D["Direction<br/>les responsables"]
    E["Entreprise<br/>toute l'équipe"]
    G["Graphisme<br/>tes connaissances"]
    C["Cours<br/>ton groupe"]
    M --> D --> E
    M --> G
    M --> C
```

Chaque case est un dépôt Git, avec ses propres lecteurs. Les flèches vont toujours vers le bas : **un dépôt lit ceux d'en dessous, et ceux d'en dessous ignorent qu'il existe.**

Tu peux commencer par un seul projet et ne relier que plus tard : rien ne sera à refaire.

L'outil est un petit programme pour Windows, Mac et Linux, sans base de données ni service en ligne. Version 0.5, à l'essai.

**Sommaire :** [un projet](#un-projet) · [registres](#les-registres-en-tableau) · [ses mots](#garder-les-mots-du-projet) · [installer](#installer) · [relier des projets](#relier-des-projets) · [l'exemple](#lexemple--une-fête-de-quartier) · [limites](#limites-connues)

## Un projet

```mermaid
flowchart LR
    Q["Question"] --> R["chercher<br/>2 à 4 mots-clés"]
    R --> F["fiche<br/>statut, liens, plan"]
    F --> L["lire<br/>la section utile"]
    L --> T["Travail"]
    T --> N["Note écrite<br/>ou corrigée"]
    N --> V["fin<br/>contrôle automatique"]
    V -. "mémoire à jour" .-> R
```

**Une note par sujet.** Elle commence par une phrase de résumé, et peut déclarer trois sortes de liens :

```markdown
---
type: decision
statut: valide
resume: On facture au mois, sans engagement.
maj: 2026-12-27
sujets: [budget]
depend_de: ["[[etude-des-prix]]"]
preuves: ["src/prix.py :: ENGAGEMENT = 0"]
---
# Facturation mensuelle

Texte, avec des liens [[autre-note]].
```

| Champ | Ce que fait le programme |
| --- | --- |
| `depend_de` | Si l'autre note change, celle-ci est signalée « à revérifier », ainsi que celles qui en dépendent |
| `remplace` | L'ancienne note sort de la recherche, mais reste dans le dépôt |
| `contredit` | La contradiction reste visible jusqu'à ce qu'elle soit tranchée |
| `preuves` | `"fichier :: passage"` : une erreur si le passage n'y est plus. `"src/prix.py#total"` : à revérifier si la fonction change |
| `revoir_le` | La note est signalée une fois la date passée |
| `doute` | La note porte une alerte partout où elle apparaît |
| `sujets` | La note rejoint un thème, y compris entre projets |

Seul `resume` est vraiment utile partout. Des notes Obsidian marchent sans conversion.

**Un changement se propage.** Ici, l'étude des prix vient d'être corrigée. L'outil signale ce qui en dépend, et l'IA ne revérifie que cela. Il compare le texte, pas les dates : un changement du même jour, ou une date oubliée, se voit aussi.

```mermaid
flowchart RL
    F["Facturation mensuelle<br/>⚠ à revérifier"] -- depend_de --> P["Étude des prix<br/>modifiée"]
    B["Budget de l'année<br/>⚠ à revérifier"] -- depend_de --> F
    L["Logo<br/>rien à faire"]
```

Une note peut dépendre d'un seul passage : `depend_de: ["[[suites#Théorème 2.4]]"]` ne réagit qu'à ce théorème. Un passage est un titre, un paragraphe qui commence en gras, ou un encadré Obsidian. `memoire lire suites#Cesàro` le lit seul.

**Une preuve peut viser une fonction du code**, `"src/prix.py#total"` ou `"src/prix.py#Panier.total"`. Changer des espaces ou une autre fonction ne déclenche rien. Le programme suit Python, R, JavaScript et TypeScript, Rust, C, Java et OCaml. Pour les autres fichiers, cite un passage.

Une fois la note relue, `memoire revu <note>` retient la version vérifiée. Dans l'autre sens, `memoire impact src/prix.py` donne les notes à relire avant de toucher à un fichier de code cité dans des `preuves`.

**L'IA lit par étapes**, du moins cher au plus cher :

| Étape | Commande | Sans terminal |
| --- | --- | --- |
| Savoir où on en est | | `ETAT.md` |
| Trouver | `memoire chercher <2 à 4 mots-clés>` | `index/accueil.md` ou `index/lexique.md` |
| Choisir | `memoire fiche <note>` | le résumé affiché dans l'index |
| Lire | `memoire lire <note>#<section>` | la note |

**Elle écrit pendant le travail.** À la fin de chaque réponse, `memoire fin` contrôle les notes modifiées et celles qui en dépendent. Il ne dit rien si tout va bien, donc il ne coûte aucun token.

**L'humain tranche.** L'IA propose les décisions et les règles, une personne les valide : `memoire valider <note> --par <nom>`. Le fichier `memoire.toml` dit, type par type, ce qui demande une validation, et le niveau de vérification : `econome`, `equilibre` ou `sur`.

Une décision modifiée après sa validation devient une erreur, comme un `statut: valide` écrit à la main. Si une IA lance `valider`, Claude Code et Codex te demandent d'abord ton accord, et l'IA doit te le dire en fin de réponse.

### Les registres en tableau

Certains projets tiennent leurs décisions, questions ou exigences dans un tableau. Déclare la forme des identifiants, et chaque ligne devient un **objet**, avec son propre statut :

```markdown
| N° | Décision | Par |
| --- | --- | --- |
| D-012 ✅ | Un prêt dure trois semaines. | Équipe |
| D-045 🟡 | Ouvrir le dimanche. | Luc |
```

```toml
[[objets]]
type = "decision"
motif = "D-[0-9]{3}"
fichiers = ["registre.md"]
titre = "Décision"
statuts = { "✅" = "valide", "🟡" = "propose" }
```

`chercher`, `fiche`, `lire`, `impact` et `liste` acceptent alors `D-012` comme une note. Une note peut dépendre d'une seule ligne, avec `depend_de: ["[[registre|D-012]]"]`. `memoire liste --type question --champ qui=luc` filtre sur une colonne. Le tableau reste tel quel, et un projet qui ne déclare rien n'est pas concerné. La même ligne rappelée sans statut dans un tableau récapitulatif compte comme une citation.

### Un journal en un seul fichier

Un projet qui note toutes ses décisions à la suite, sous des titres datés, garde son fichier. Chaque entrée devient un objet :

```markdown
## 12 mars 2026 · Inscription dès 16 ans

Remplace : [[2 janvier 2026 · Inscription libre]]

Il faut 16 ans pour s'inscrire.
```

```toml
[[objets]]
type = "decision"
forme = "journal"
fichiers = ["DECISIONS.md"]
defaut = "valide"
```

L'entrée remplacée sort de la recherche, sans toucher à son texte. Écris `Remplace en partie :` si le reste tient encore : les deux entrées sont montrées, la plus récente d'abord. Un lien `[Règle actuelle](#titre)` dans l'ancienne entrée suffit aussi. Une phrase comme « remplacée le 3 mars » ou « Remplace la règle du 3 mars » est lue si la date mène à une seule entrée ; sinon l'entrée porte une alerte, et `verifier` liste celles à préciser. Une ligne `Statut : refusé` change le statut d'une seule entrée. Dates lues : `2026-03-12`, `12/03/2026`, `12 mars 2026`.

Le même journal en anglais se lit aussi : `Status: Proposed`, `Supersedes: [[...]]`, « Supersedes the decision of 2026-01-02 ».

### Un remplacement écrit dans une note

Entre deux notes, une ligne qui commence par « Remplace [[ancienne]] », « Remplacée par [[nouvelle]] », « Supersedes » ou « Superseded by » suffit, avec un lien Obsidian ou Markdown. Les dossiers de décisions au format ADR marchent donc sans retouche, et « Superseded by ADR-0004 » mène au fichier numéro 4 du même dossier. L'ancienne sort alors de la recherche. Si son en-tête déclare un autre statut, il garde le dernier mot et `verifier` signale le désaccord. Une note encore proposée ne remplace rien. Une étape de liste comme « - Remplace [[le filtre]] » est lue comme une consigne, pas comme un remplacement.

Dans l'en-tête, `remplace: ["[[ancienne#Section]]"]` vise une seule section : `valider` laisse alors le reste de l'ancienne en vigueur.

### Dire ce que contient un dossier

Des décisions sans en-tête, rangées dans un même dossier, n'ont pas à être modifiées une par une :

```toml
[dossiers.types]
"docs/adr" = "decision"
```

Toute note de ce dossier qui ne déclare pas de type prend celui-là. Un sous-dossier peut en recevoir un autre. Sans statut déclaré, une décision est affichée sans statut, jamais comme validée. `memoire examiner` propose ces lignes d'après le nom des dossiers.

### Garder les mots du projet

Un projet qui a déjà ses statuts, ses types et ses relations les garde. Il dit seulement ce que chacun veut dire, parmi un petit nombre de sens communs :

```toml
[statuts]
echec = "refuse"          # signalé « ne la repropose pas »
"en relecture" = "propose"

[relations]
demontre = "depend_de"    # propage le doute
illustre = "cite"         # relie, sans conséquence

[champs]
modifie = "maj"
```

Les notes ne changent pas, et les commandes affichent les mots du projet. Les autres projets n'en lisent que le sens : l'arbre mère montre `choix (decision) · en relecture (propose)`. C'est ce qui permet de relier deux projets qui ne parlent pas pareil. `memoire examiner` lit un projet existant et propose ces blocs, sans rien écrire.

Un mot rattaché au mauvais sens fausserait les contrôles sans bruit. Les sens communs ne peuvent donc pas être redéfinis, et `memoire fin` montre à l'humain tout changement de sens ou de validation. Pour un projet neuf, prends les mots de l'outil.

### Comparer les chiffres à leurs preuves

Pour un projet de recherche ou de finance, ajoute `chiffres = true` à un type, par exemple sous `[types.note]`, qui avertit. Une note peut nommer ses seuls chiffres importants, avec `chiffres: [45]` : les durées et les réglages cités dans le résumé sont alors ignorés, et `chiffres = "erreur"` dans `memoire.toml` bloque sur ceux-là. Chaque nombre du résumé doit alors se trouver dans les `preuves` de la note, à l'arrondi près. Un nombre calculé se déclare : `calcules: [13]`.

**L'absence d'alerte ne veut pas dire que le chiffre est juste.** Le programme ne lit pas les unités, ne contrôle que le résumé, et ne sait pas si la preuve elle-même est fausse.

**Rien d'autre n'est stocké.** `index/` se recalcule entièrement à partir des notes.

## Installer

Le programme, une fois par machine, sans rien compiler. Sous Windows, dans PowerShell :

```powershell
irm https://raw.githubusercontent.com/parzival-data/memoire-ia/v0.5.2/installer.ps1 | iex
```

Sous Mac et Linux :

```sh
curl -fsSL https://raw.githubusercontent.com/parzival-data/memoire-ia/v0.5.2/installer.sh | sh
```

Les deux scripts prennent la version 0.5.2 et vérifient sa somme de contrôle. Avec [Rust](https://rustup.rs) 1.89 ou plus, tu peux aussi compiler : `cargo install --locked --git https://github.com/parzival-data/memoire-ia --tag v0.5.2`.

Puis dans chaque projet :

```sh
memoire installer mon-projet
cd mon-projet
# remplis memoire.toml et ETAT.md
memoire construire
memoire verifier
```

Aucun fichier existant n'est remplacé : `installer` affiche ce qu'il manque dans les fichiers que tu avais déjà. À plusieurs, chacun peut recalculer `index/` sur sa branche : le fichier `.gitattributes` évite les conflits, et `memoire construire` remet l'index en ordre après la fusion.

### Passer un projet à une version plus récente

1. Relance la commande d'installation ci-dessus : le programme est remplacé, une fois par machine.
2. Dans chaque projet, lance `memoire verifier`. S'il signale que GitHub contrôle le projet avec une ancienne version, l'IA remplace ce numéro dans `.github/workflows/memoire.yml`.
3. Lance `memoire construire`, puis `memoire verifier`. Une page d'index « en retard » après un changement de version est normale : cette commande la remet à jour.

Les notes et `memoire.toml` ne changent pas. Un projet sans erreur en 0.5.0 le reste, ce qu'un test contrôle à chaque version ; de nouveaux avertissements peuvent apparaître. Depuis la 0.4 seulement, fais valider de nouveau tes décisions : `verifier` les liste.

Dans Codex, accepte une fois le contrôle automatique avec `/hooks`.

Sous Windows, si une IA reçoit des accents illisibles par PowerShell, elle doit lancer d'abord `[Console]::OutputEncoding = [Text.Encoding]::UTF8`. La règle est dans le modèle.

## Relier des projets

### Pourquoi

Un projet isolé ne répond pas à « où en sont tous mes budgets ? », et ne profite pas de ce que tu as appris ailleurs. Une mémoire unique le ferait, mais elle mélangerait tout : trop de sujets pour l'IA, et des informations visibles par les mauvaises personnes.

Ici, chaque projet reste complet et utilisable seul. Ce qui les relie se trouve au-dessus, dans un dépôt appelé **couche**. La couche la plus haute est l'**arbre mère**. Elle permet de :

- savoir de quel projet on parle, puis y aller directement ;
- chercher dans plusieurs projets à la fois, ou les comparer ;
- suivre un thème présent dans plusieurs projets ;
- garder à part ce que les autres lecteurs n'ont pas à voir ;
- réutiliser dans un projet ce qu'on a appris dans un autre.

### Construire un dépôt au-dessus d'autres

Une couche est une mémoire comme les autres, avec ses notes et ses règles. Elle a en plus une liste de projets.

1. Place les dépôts côte à côte sur ta machine, puis crée la couche :

   ```sh
   memoire installer arbre-mere --couche
   ```

2. Déclare chaque projet dans `arbre-mere/memoire.toml` :

   ```toml
   [[projets]]
   nom = "entreprise"       # le nom qu'il se donne dans son propre memoire.toml
   resume = "Un logiciel de réservation."
   themes = ["travail"]
   chemin = "../entreprise"
   ```

3. Vérifie, puis sers-t'en :

   ```sh
   memoire verifier
   memoire ou regarde les réservations     # de quel projet parle-t-on ?
   memoire projets --etat                  # tous les projets et leur état
   memoire chercher tarifs --projets       # chercher partout
   memoire themes budget                   # les notes de budget, projet par projet
   ```

Rien n'est recopié : la couche lit les projets là où ils sont. Elle peut elle-même être reliée par une autre, autant de fois qu'il le faut. L'arbre mère voit alors aussi les projets des étages du dessous.

**Quand ajouter une couche ?** Quand les lecteurs changent. Pour un simple sujet, un dossier suffit.

### Insérer une brique entre deux autres

```mermaid
flowchart LR
    subgraph Avant
        direction TB
        M1["Arbre mère"] --> E1["Entreprise"]
    end
    subgraph Après
        direction TB
        M2["Arbre mère"] --> P2["Pôle"] --> E2["Entreprise"]
    end
    Avant ~~~ Après
```

1. Crée `pole` avec `--couche` et relie-lui `entreprise`.
2. Dans l'arbre mère, relie `pole`. Tu peux retirer `entreprise` ou le garder : il ne sera compté qu'une fois.
3. Lance `memoire verifier` dans l'arbre mère.

Aucune note ne change, car un lien `[[entreprise:note]]` suit le nom du projet, pas sa place. Un projet doit donc porter le même nom partout.

### Les thèmes communs

Chaque projet est un arbre de dossiers et de notes. Un thème est un nœud posé au-dessus, qui relie les notes de plusieurs arbres :

```mermaid
flowchart TD
    T(["thème : budget"])
    subgraph Entreprise
        A["Dépenses de l'année"]
    end
    subgraph Association
        B["Coûts du festival"]
    end
    subgraph Maison
        C["Budget des travaux"]
    end
    T --- A
    T --- B
    T --- C
```

Il est calculé à partir des sujets, des dossiers et des titres : un mot présent dans deux projets suffit. Les projets gardent leurs mots. C'est l'arbre mère qui sait que « dépenses » et « coûts » mènent à `budget`, dans son [`memoire.toml`](arbre-mere/memoire.toml). C'est aussi là qu'un thème se renomme, se range dans un autre ou se retire.

### Réutiliser ses connaissances : domaines et méthodes

```mermaid
flowchart LR
    subgraph prive["Privé"]
        D["Domaine<br/>le graphisme"]
        M["Méthode<br/>faire la charte"]
    end
    subgraph partage["Projet partagé"]
        R["Résultat<br/>la charte graphique"]
    end
    M -- depend_de --> D
    M -- "produit, après accord" --> R
```

- Un **domaine** est une base de connaissances dans son propre dépôt.
- Une **méthode** l'applique à un besoin précis. C'est une note de la couche privée.
- Le **résultat** seul entre dans le projet partagé, et se comprend sans le reste.

Si le domaine évolue, la méthode est signalée « à revérifier ». Le projet ne bouge pas tant que personne ne l'a demandé.

### Ce qui est privé le reste

1. Pour travailler sur un projet partagé, ouvre la conversation dans ce projet : l'IA n'y voit rien de privé.
2. Depuis une couche privée, l'IA demande un accord avant d'écrire plus bas, et dit ce qui est privé à l'origine. `memoire fin` le rappelle.
3. Un lien vers une couche située au-dessus est une erreur, et `verifier` signale un lecteur qui n'a pas accès à tout ce que sa couche relie.

Le programme ne reconnaît pas une information privée reformulée : relis avant d'envoyer.

## Toutes les commandes

`memoire aide` les liste. `--json` donne une réponse pour un programme avec `chercher`, `fiche`, `impact`, `liste`, `a-revoir`, `verifier`, `ou`, `projets` et `themes`.

De temps en temps, demande à ton IA : « traite `memoire a-revoir` ». Elle reprend les cinq notes les plus risquées, au lieu d'un audit complet.

## L'exemple : une fête de quartier

[`exemple/`](exemple/index/accueil.md) est une petite mémoire fictive, déjà remplie : une décision qui en remplace une autre, un budget qui dépend d'un inventaire, une preuve dans un fichier de prix, une contradiction ouverte et un tableau de questions. Essaie les commandes sans rien préparer :

```sh
memoire --racine exemple chercher tentes euros
memoire --racine exemple fiche budget
memoire --racine exemple liste --type question --statut ouvert
```

Change ensuite le prix d'une tente dans `exemple/tarifs.csv` et lance `memoire --racine exemple verifier` : la preuve de l'inventaire n'est plus vraie, et l'outil le dit.

## Limites connues

- La recherche porte sur les mots, pas sur le sens : « TVA » ne trouve pas « taxes ». Quand aucune note ne réunit l'essentiel de la demande, l'outil le dit et montre les sujets du projet, pour que l'IA reformule.
- Une clé d'accès n'est reconnue que si elle a une forme connue (OpenAI, GitHub, AWS, Google, Slack, clé privée).
- Sans Git, `memoire fin` ne sait pas ce qui vient de changer : il dit chaque anomalie une fois par conversation.
- Deux notes qui donnent des chiffres contraires ne sont pas repérées sans `depend_de` ni `contredit`.
- Une phrase fausse sans preuve ni dépendance n'est pas détectée.
- Si une IA écrit une dépendance et change la note visée dans la même réponse, ce changement-là passe inaperçu.
- `valide_par` dit qui a validé, il ne le prouve pas. Pour un vrai verrou, protège la branche `main` et exige ta relecture.
- Les pages `index/communs/` se recalculent sur une machine qui a tous les projets. S'il en manque un, les anciennes pages sont gardées.
- Les tokens affichés sont estimés à 3,5 caractères par token.
