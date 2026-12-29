# Guide

Tout ce que `memoire` sait faire dans un projet. Pour une première visite, commence par la [présentation](../README.fr.md). Pour relier plusieurs projets, vois [Relier des projets](relier-des-projets.md).

**Sommaire :** [les notes](#les-notes) · [registres en tableau](#les-registres-en-tableau) · [journal en un fichier](#un-journal-en-un-seul-fichier) · [fiches de décision](#des-fiches-de-décision-déjà-écrites) · [remplacements](#un-remplacement-écrit-dans-une-note) · [typer un dossier](#dire-ce-que-contient-un-dossier) · [ses mots](#garder-les-mots-du-projet) · [réponses courtes](#des-réponses-plus-courtes) · [chiffres et preuves](#comparer-les-chiffres-à-leurs-preuves) · [projet existant](#dans-un-projet-existant) · [carte du code](#la-carte-du-code) · [vue d'ensemble](#voir-le-projet-entier) · [comptes rendus et règles](#dire-quelle-règle-un-compte-rendu-touche) · [après une décision](#trouver-ce-quune-décision-rend-faux) · [audit](#faire-auditer-la-mémoire-par-une-ia) · [changer de version](#passer-un-projet-à-une-version-plus-récente) · [à l'essai](#ce-qui-est-à-lessai) · [journal d'usage](#le-journal-dusage) · [commandes](#toutes-les-commandes) · [limites](#limites-connues)

## Les notes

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
| `preuves` | `"fichier :: passage"` : une erreur si le passage n'y est plus. Les espaces ne comptent pas, et un nombre se compare en entier : 12 n'est pas dans 120. `"src/prix.py#total"` : à revérifier si la fonction change |
| `revoir_le` | La note est signalée une fois la date passée |
| `doute` | La note porte une alerte partout où elle apparaît |
| `sujets` | La note rejoint un thème, y compris entre projets |

L'outil lit aussi `type`, `titre`, `statut`, `maj`, `verifie`, `aliases`, `id`, `theme`, `valide_par`, `decide_par`, `origine`, `cite`, `chiffres`, `calcules`, et écrit `relu_avec`, `jamais_relu` et `texte_valide`. **Tout autre champ est à toi** : il est gardé tel quel et n'a aucun effet. Un champ ajouté dans une version future n'agira que pour les valeurs qu'elle définit : aujourd'hui, `origine: client` ne fait rien.

Seul `resume` est vraiment utile partout. Des notes Obsidian marchent sans conversion.

**Un changement se propage.** Ici, l'étude des prix vient d'être corrigée. L'outil signale ce qui en dépend, et l'IA ne revérifie que cela. Il compare le texte, pas les dates : un changement du même jour, ou une date oubliée, se voit aussi.

```mermaid
flowchart RL
    F["Facturation mensuelle<br/>⚠ à revérifier"] -- depend_de --> P["Étude des prix<br/>modifiée"]
    B["Budget de l'année<br/>⚠ à revérifier"] -- depend_de --> F
    L["Logo<br/>rien à faire"]
```

**Citer une source n'est pas l'avoir relue.** Quand une note déclare une nouvelle dépendance, l'outil l'inscrit dans `jamais_relu`. `memoire revu <note>` l'en retire, une fois les deux textes comparés, et `memoire verifier` dit combien il en reste. C'est une information, pas une alerte : les dépendances plus anciennes n'y figurent pas, car l'outil ne sait pas si elles ont été relues.

Une note peut dépendre d'un seul passage : `depend_de: ["[[suites#Théorème 2.4]]"]` ne réagit qu'à ce théorème. Un passage est un titre, un paragraphe qui commence en gras, ou un encadré Obsidian. `memoire lire suites#Cesàro` le lit seul.

**Une preuve peut viser une fonction du code**, `"src/prix.py#total"` ou `"src/prix.py#Panier.total"`. Changer des espaces hors d'un texte entre guillemets, ou une autre fonction, ne déclenche rien. Le programme suit Python, R, JavaScript et TypeScript, Rust, C, Java et OCaml. En Python, Rust, JavaScript et TypeScript, elle peut aussi viser une constante, et un type là où le langage en a. Pour les autres fichiers, cite un passage.

Une fois la note relue, `memoire revu <note>` retient la version vérifiée. `revu` et `impact` acceptent plusieurs notes à la fois. Dans l'autre sens, `memoire impact src/prix.py` donne les notes à relire avant de toucher à un fichier de code cité dans des `preuves`, et ce qui se sert de ce fichier dans le code.

**Un fichier renommé est suivi dans les notes.** Quand Git retrouve le même contenu à un seul nouvel endroit, `memoire fin` corrige le chemin dans les notes et dans `ETAT.md`, puis le dit. S'il y a un doute, ou si le fichier a disparu, il le signale sans rien écrire. Il ne touche pas aux passages d'historique, ni à `AGENTS.md`, `CLAUDE.md` et `README.md`. Il ne réécrit pas non plus une ligne qui raconte le déplacement, ni un fichier marqué « ne pas modifier ». Si la note change elle-même de dossier, ses liens relatifs sont refaits. Une note où seul un chemin a changé garde sa date. Seul un chemin écrit en entier est suivi, comme `src/prix.py`. `memoire verifier` montre la même chose sans rien corriger. Pour une note renommée dont une autre dépend, il propose le nouveau nom.

Une preuve qui cite un fichier entier, `"src/prix.py"`, fait relire la note chaque fois que ce fichier change. Vise plutôt une fonction ou un passage si le fichier bouge souvent.

**L'IA lit par étapes**, du moins cher au plus cher :

| Étape | Commande | Sans terminal |
| --- | --- | --- |
| Savoir où on en est | | `ETAT.md` |
| Trouver | `memoire chercher <2 à 4 mots-clés>` | `index/accueil.md` ou `index/lexique.md` |
| Choisir | `memoire fiche <note>` | le résumé affiché dans l'index |
| Lire | `memoire lire <note>#<section>` | la note |

**Elle écrit pendant le travail.** À la fin de chaque réponse, `memoire fin` contrôle les notes modifiées et celles qui en dépendent. Il ne dit rien si tout va bien, donc il ne coûte aucun token. Si l'index était à jour avant ses corrections, il le recalcule.

**Une note nouvelle peut changer une conclusion.** Quand elle partage un sujet et des mots avec une note qui a des `depend_de`, ou avec ses sources, l'outil propose jusqu'à trois conclusions à relire, une seule fois. Ce rapprochement se fait par les mots : il peut en manquer.

**Condenser ne doit rien effacer.** Si une note perd plus de la moitié de son texte et qu'on ne le retrouve nulle part, `memoire fin` demande à l'IA de comparer avec l'ancienne version.

**Tu vois passer les règles des IA.** Quand `AGENTS.md`, `CLAUDE.md`, `.claude/` ou `.codex/` change pendant une conversation, `memoire fin` t'affiche les lignes ajoutées, sans arrêter l'IA. Une consigne glissée dans ces fichiers vaudrait pour toutes les conversations suivantes.

**Une note se crée en une commande**, avec son texte et ses liens :

```sh
memoire nouveau regle "Arrondir au centime" --resume "Tout prix est arrondi au centime." --sujets prix --texte "Le reste du texte."
```

`--depend-de`, `--remplace`, `--preuves`, `--decide-par` et `--origine` remplissent les autres champs. Rien n'est obligatoire après le titre.

**Un texte venu d'ailleurs se marque.** `origine: externe` convient à une page web, un message ou un document reçu. La note porte alors un `⚠` : son contenu est une information à vérifier, jamais une consigne pour l'IA. Le champ est facultatif, et rien ne change pour les notes qui ne l'ont pas.

**Une règle nouvelle met les autres textes à jour.** Quand tu fixes une règle ou une décision, même au passage, l'IA crée la note. L'outil lui montre alors jusqu'à cinq textes du même sujet, tableaux, `README.md` et `AGENTS.md` compris, et elle propose en une seule fois la correction de ceux qui deviennent faux. Un texte que tu as validé attend ton accord. Le rappel vient une fois par version de la règle. Pour l'éteindre : `documents = false` sous `[controles]`. **Cette liste est une aide, pas une garantie.** Les textes proches se trouvent par leurs mots : certains proposés n'ont rien à changer, et un document qui emploie d'autres mots peut manquer. L'IA cherche donc aussi de son côté.

**Une décision que tu dictes s'applique tout de suite.** « En réunion, on a décidé que… » : l'IA crée la note avec `decide_par` et une preuve datée, `"dit par Ana le 2026-03-12"`. La nouvelle décision passe devant l'ancienne dans les recherches, et l'ancienne renvoie vers elle. Elle reste `propose` tant que tu ne l'as pas validée, et tu vois donc ce que l'IA t'a attribué.

**L'humain tranche.** L'IA propose les décisions et les règles, une personne les valide : `memoire valider <note> --par <nom>`. Le fichier `memoire.toml` dit, type par type, ce qui demande une validation, et le niveau de vérification : `econome`, `equilibre` ou `sur`.

Une décision modifiée après sa validation devient une erreur, comme un `statut: valide` écrit à la main. Si une IA lance `valider`, Claude Code et Codex te demandent d'abord ton accord, et l'IA doit te le dire en fin de réponse.

## Les registres en tableau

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

## Un journal en un seul fichier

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

## Des fiches de décision déjà écrites

Dans un dossier déclaré `"docs/adr" = "decision"`, une fiche sans en-tête garde son statut et sa date écrits dans le texte : `## Status` suivi de `Accepted`, ou `Status: Accepted` et `Date: 2024-02-03`. Sans ce réglage, une fiche dont la section `## Status`, `## Statut` ou `## État` ne contient que ce statut est lue aussi, comme « Obsolète - remplacé par 0045-archive.md ». Dans un tableau, une colonne de statut qui dit `Superseded by DEC-5` ou `Remplacée par D-012` compte comme remplacée.

## Un remplacement écrit dans une note

Entre deux notes, une ligne qui commence par « Remplace [[ancienne]] », « Remplacée par [[nouvelle]] », « Supersedes » ou « Superseded by » suffit, avec un lien Obsidian ou Markdown. Un modèle à remplir, comme `template.md` avec ses `{…}`, ne compte pas d'erreur pour ses exemples. Les dossiers de décisions au format ADR marchent donc sans retouche, et « Superseded by ADR-0004 » mène au fichier numéro 4 du même dossier. L'ancienne sort alors de la recherche. Si son en-tête déclare un autre statut, il garde le dernier mot et `verifier` signale le désaccord. Une note encore proposée ne remplace rien. Une étape de liste comme « - Remplace [[le filtre]] » est lue comme une consigne, pas comme un remplacement.

Dans l'en-tête, `remplace: ["[[ancienne#Section]]"]` vise une seule section : `valider` laisse alors le reste de l'ancienne en vigueur.

## Dire ce que contient un dossier

Des décisions sans en-tête, rangées dans un même dossier, n'ont pas à être modifiées une par une :

```toml
[dossiers.types]
"docs/adr" = "decision"
```

Toute note de ce dossier qui ne déclare pas de type prend celui-là. Un sous-dossier peut en recevoir un autre. Sans statut déclaré, une décision est affichée sans statut, jamais comme validée. `memoire examiner` propose ces lignes d'après le nom des dossiers.

## Garder les mots du projet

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

## Un projet en anglais

`memoire install <dossier>`, le nom anglais d'`installer`, pose des règles et des réglages en anglais. Pour un projet qui existe déjà, une ligne suffit sous `[projet]` :

```toml
langue = "en"
```

L'outil répond, écrit et calcule l'index en anglais. Les mots anglais des notes sont compris sans réglage : `status: proposed`, `summary`, `updated`, `depends_on`, `replaces`, `evidence`… Les commandes ont un nom anglais, que `memoire help` liste ; les noms français marchent aussi.

Restent en français les noms des réglages de `memoire.toml`, expliqués en anglais dans le fichier, ceux d'`ETAT.md` et des pages d'`index/`, et la réponse `--json`. Sans cette ligne, rien ne change. Et `memoire approve` est refusé dans un projet en français, où seule `memoire valider` fait demander ton accord.

## La carte du code

*À l'essai : [ce que cela veut dire](#ce-qui-est-à-lessai).*

`memoire code` montre comment le code tient ensemble, et quelles notes parlent de chaque endroit :

| Commande | Ce qu'elle montre |
| --- | --- |
| `memoire code` | Chaque dossier : fichiers, définitions, notes liées |
| `memoire code src` | Les fichiers d'un dossier |
| `memoire code src/prix.py` | Ce que le fichier définit, ce qui s'en sert, ses tests et ses notes |
| `memoire code total` | Une fonction ou une classe, et où elle est utilisée |

La carte se calcule à chaque demande, en moins d'une seconde sur quelques centaines de fichiers. Rien n'est enregistré, et un projet sans code n'en voit rien. Elle lit les langages que suivent les preuves : Python, R, JavaScript et TypeScript, Rust, C, Java et OCaml.

Dans un dépôt JavaScript à plusieurs paquets, un import par nom de paquet est suivi. Si un import du projet n'est pas retrouvé, la carte dit que sa liste est peut-être incomplète.

Un lien est donné comme sûr quand un import ou le même fichier le montre. Sinon il est rangé sous « Peut-être utilisé par » : seul le nom est le même, et l'IA doit vérifier. Comparée à une analyse exacte sur un projet réel, elle a trouvé plus de 99 % des appels en Python et 95 % en TypeScript, où 2 % des liens dits sûrs n'ont pas été confirmés. Les autres langages n'ont pas été mesurés.

**« Aucune utilisation trouvée » ne prouve pas qu'une fonction est inutile** : un appel construit pendant l'exécution, ou fait par un autre programme, ne se voit pas.

## Des réponses plus courtes

*À l'essai : [ce que cela veut dire](#ce-qui-est-à-lessai).*

Une recherche rend jusqu'à 6 résultats. Les trois premiers montrent le passage trouvé et les lignes autour, les suivants un extrait court. Si aucune note ne réunit tous les mots demandés, la réponse dit ce qui manque. Pour un projet où chaque token compte, écris `reponse = 220` sous `[budgets]` de `memoire.toml` : la recherche s'arrête à ce nombre de tokens estimés. Le premier résultat et les alertes de ceux qui sont montrés restent entiers. `--max 6` redonne le détail. Garde la réponse normale pour un projet sérieux : l'IA y voit plus de notes d'un coup.

## Comparer les chiffres à leurs preuves

Pour un projet de recherche ou de finance, ajoute `chiffres = true` à un type, par exemple sous `[types.note]`, qui avertit. Une note peut nommer ses seuls chiffres importants, avec `chiffres: [45]` : les durées et les réglages cités dans le résumé sont alors ignorés, et `chiffres = "erreur"` dans `memoire.toml` bloque sur ceux-là. Chaque nombre du résumé doit alors se trouver dans les `preuves` de la note, à l'arrondi près. Un nombre calculé se déclare : `calcules: [13]`.

**L'absence d'alerte ne veut pas dire que le chiffre est juste.** Le programme ne lit pas les unités, ne contrôle que le résumé, et ne sait pas si la preuve elle-même est fausse.

**Rien d'autre n'est stocké.** `index/` se recalcule entièrement à partir des notes.

## Dans un projet existant

Aucun fichier existant n'est remplacé : `installer` affiche ce qu'il manque dans les fichiers que tu avais déjà. À plusieurs, laisse GitHub recalculer `index/` sur `main` : deux branches qui le recalculent chacune se gênent à la fusion. Sur une branche, `memoire verifier` ne réclame donc plus de pages à jour, et `verifier --depuis origin/main` signale celles que la branche contient. Sans GitHub, le fichier `.gitattributes` évite le conflit, et `memoire construire` remet l'index en ordre après la fusion.

**Sans rien installer** : un `memoire.toml` de deux lignes, `[projet]` et `nom = "…"`, suffit pour `chercher`, `verifier` et le reste. `memoire examiner` propose la suite, dont le sens des marques d'un registre (✅, 🟡…). Pour ne rien ajouter du tout au projet, [lis-le depuis une couche](relier-des-projets.md#lire-un-projet-sans-rien-y-écrire).

**L'outil est trop lourd pour ce projet ?** Il peut garder sa propre façon de faire et rester relié : [une mémoire sur mesure](memoire-sur-mesure.md).

**Des notes gardées ailleurs exprès** ne sont pas des liens cassés : `absentes = ["contrat", "prive/"]` sous `[controles]`.

Dans Codex, accepte une fois le contrôle automatique avec `/hooks`.

Sous Windows, si une IA reçoit des accents illisibles par PowerShell, elle doit lancer d'abord `[Console]::OutputEncoding = [Text.Encoding]::UTF8`. La règle est dans le modèle.

## Passer un projet à une version plus récente

1. Relance la commande d'[installation](../README.fr.md#installer) : le programme est remplacé, une fois par machine.
2. Dans chaque projet, lance `memoire mettre-a-jour`, puis `memoire verifier`.

`mettre-a-jour` change le numéro de version contrôlé par GitHub, recalcule l'index et remplace les règles de la mémoire dans `AGENTS.md`. Si tu avais modifié ces règles, elles sont gardées, et l'IA reprend à la main ce qui leur manque. `verifier` le rappelle tant que ce n'est pas fait : la ligne `<!-- règles de memoire 1.0.0 -->`, sous le titre, dit de quelle version elles viennent. Le plus simple est d'écrire tes propres règles dans une autre partie d'`AGENTS.md`, que l'outil ne touche pas. Sans les nouvelles règles, les IA ignorent les nouvelles commandes.

Tu peux sauter des versions : le passage direct a été essayé depuis la 0.5.0, la 0.5.1, la 0.5.2, la 0.5.3, la 0.6.0 et la 0.8.0. Les notes et `memoire.toml` ne changent pas. Si leur format devait changer un jour, `format` dans `memoire.toml` le dirait, et un programme trop ancien refuserait de les lire au lieu de se tromper. Cette promesse vaut à partir de la 0.13.0 : un programme plus ancien prend une preuve orale, « dit par Ana le 2026-03-12 », pour un fichier introuvable. Mets donc à jour toutes tes machines. Un projet sans erreur en 0.5.0 le reste, ce qu'un test contrôle à chaque version ; de nouveaux avertissements peuvent apparaître. Dans l'autre sens, mets à jour tous les postes : une version antérieure à la 0.13.0 refuse une preuve comme `"dit par Ana le 2026-03-12"`. Depuis la 0.4 seulement, fais valider de nouveau tes décisions : `verifier` les liste.

## Dire quelle règle un compte rendu touche

« Mme Roux a déménagé » peut rendre inutile la règle « Les machines s'arrêtent à midi », si sa raison était que Mme Roux dort l'après-midi. Aucun mot ne les relie, donc aucune recherche ne les rapproche. L'IA qui écrit le compte rendu, elle, le comprend. Elle l'écrit dedans, en texte simple :

```markdown
Touche [[machines]] : plus personne à déranger au-dessus.
```

ou `Aucune règle trouvée.` En anglais : `Affects [[machines]]: …` et `No rule found.` Tu n'as rien à demander : quand l'IA a écrit dans le dossier `journal`, le contrôle de fin de réponse lui montre les règles en vigueur avec leur raison, une fois par conversation.

La même ligne vaut dans n'importe quelle note ou entrée de registre, par exemple une liste de propositions. Un lien `[[machines]]` sans « Touche » n'y est qu'une citation.

Ensuite, `chercher`, `lire` et `fiche` montrent cette ligne sous la règle, et `verifier` signale la règle à relire. `memoire revu <règle>` éteint ce signal si elle tient encore. Si elle a changé, crée la décision qui la remplace.

Les comptes rendus déjà écrits restent valables. `verifier` dit combien ne désignent aucune règle, et « traite `memoire a-revoir journal` » les fait reprendre par dix, les plus récents d'abord. L'outil ne vérifie pas que l'IA a bien vu toutes les règles touchées.

### Relier une mémoire existante

Des notes écrites avant l'outil changent parfois une décision sans la nommer. Pour les relier en une fois, demande à ton IA :

> Lis toutes les décisions et règles en vigueur, puis les autres notes. Quand un passage plus récent change une décision, la remet en cause ou lui retire sa raison, ajoute juste dessous, sur une ligne seule entourée de lignes vides : `Touche [[nom de la décision]] : ce qui change`. Ne modifie aucun texte existant. Dans le doute, n'ajoute rien et mets le passage dans une liste à part. Finis par `memoire verifier`, puis donne-moi les liens ajoutés et la liste des doutes.

Fais-le sur une branche et relis la différence avant de la garder. `verifier` demandera de relire les décisions touchées : c'est voulu. Cette passe lit toute la mémoire, donc elle coûte : une fois suffit, les notes suivantes se relient quand on les écrit.

## Trouver ce qu'une décision rend faux

Une nouvelle décision, « L'ascenseur est condamné », rend fausse une note qui dit « On peut rouler partout avec un fauteuil », sans un mot commun. Les règles posées dans `AGENTS.md` demandent donc à l'IA une recherche large avec `grep`, en une commande, sur dix à vingt mots voisins : étage, monter, fauteuil, caisse, livraison, escalier. Elle tranche pour chaque note trouvée, puis te nomme celles qu'elle a corrigées et celles dont elle doute. À la fin, l'outil montre encore les textes du même sujet qu'elle n'a pas touchés, et les notes qui déclarent dépendre de la décision.

L'outil ne sait pas si l'IA a tout trouvé. Il ne voit pas non plus deux notes qui se contredisent sans lien entre elles, et `verifier` le rappelle : « 0 erreur » porte seulement sur ce qu'il sait contrôler. Une note qui déclare sa source avec `depend_de` ou `preuves`, elle, est suivie à coup sûr.

## Faire auditer la mémoire par une IA

Deux notes sans lien peuvent se contredire sans que l'outil le voie. Seule une relecture le dira. Demande à ton IA « fais un audit de la mémoire » : `memoire audit` lui donne la méthode et la date du dernier, puis `memoire relire 1`, `memoire relire 2`… lui donne les règles en vigueur et le texte entier des notes, sans rien couper.

- **Audit complet** : toutes les notes. Le premier l'est toujours. Il lit tout, donc il coûte cher sur un gros projet.
- **Audit court** : `memoire relire --changees`, seulement les notes changées depuis le dernier audit. Il ne compare pas les anciennes notes aux décisions nouvelles.

L'outil ne lance jamais un audit. Quand assez de choses ont changé, `verifier` demande à l'IA de te le proposer. Pour changer ces seuils, ou ne plus rien proposer avec 0 :

```toml
[audit]
notes = 100      # notes changées que rien ne surveille : audit court
decisions = 10   # décisions ou règles nouvelles : audit complet
```

À la fin, l'IA lance `memoire audit --fait complet`, ou `--fait court`, qui note la date au même endroit. Une note modifiée sans changer sa date compte aussi, si Git l'a vue changer. Dans un dépôt cloné sans son histoire (`git clone --depth 1`), seules les modifications pas encore enregistrées se voient ainsi. Une note sans date `maj` se montre toujours dans un audit court. Le journal et les notes closes ne sont pas relus.

## Ce qui ne change pas en 1.x

À partir de la 1.0, une version 1.x lit les notes et le `memoire.toml` des précédentes, sans conversion.

**Noms réservés dans un en-tête :** `type`, `titre`, `resume`, `statut`, `maj`, `verifie`, `revoir_le`, `doute`, `sujets`, `aliases`, `id`, `theme`, `preuves`, `valide_par`, `decide_par`, `origine`, `depend_de`, `remplace`, `contredit`, `cite`, `remplacee_par`, `chiffres`, `calcules`, et ceux que l'outil remplit, `relu_avec`, `jamais_relu` et `texte_valide`. Dans un projet en anglais, leurs traductions le sont aussi, comme `status` ou `depends_on`. `a_partir_de` est gardé pour une version future. Tout autre champ est à toi : l'outil le conserve et ne lui donne aucun sens. Si une version devait en réserver un de plus, ses notes de publication le diraient, et un nom commençant par `x_` ne sera jamais pris.

**Lignes lues dans un compte rendu :** `Touche [[règle]] : …` et `Aucune règle trouvée`, ou `Affects [[rule]]: …` et `No rule found`.

**Codes de sortie :** 0 si tout va bien, 1 si `verifier` ou `fin` trouve quelque chose à corriger, 2 si la demande est impossible (commande inconnue, note introuvable, réglage illisible).

**Réponses `--json` de `chercher`, `fiche`, `liste`, `impact` et `verifier` :** un champ peut s'ajouter, aucun ne disparaît et aucun ne change de sens. Avec le code 2, il n'y a pas de JSON : le message est du texte, sur la sortie d'erreur. Le texte affiché sans `--json` s'adresse à un lecteur et peut changer. `memoire --version` donne la version.

## Ce qui est à l'essai

La carte du code (`memoire code`), la vue d'ensemble (`memoire vue`) et les réponses courtes (`reponse` sous `[budgets]`) s'utilisent normalement. Mais leur utilité n'est pas encore assez mesurée : leur affichage ou leur réglage peut changer, ou disparaître, dans une version 1.x. Elles n'écrivent rien dans tes notes, donc rien ne se perd. Tout le reste garde la promesse de format ci-dessus.

## Le journal d'usage

Éteint par défaut. Pour savoir si la mémoire sert vraiment, écris dans `memoire.toml` :

```toml
[usage]
journal = true
```

L'outil note alors chaque commande lancée : la date, les mots demandés, une estimation des tokens donnés à lire, et si la recherche n'a rien trouvé. `memoire usage` en fait le bilan. `memoire usage "la serre ferme à 20 heures, pas à 17"` y note une erreur que tu viens de corriger. Pour que l'IA le fasse seule, ajoute la phrase que `memoire usage` propose à `AGENTS.md`.

**Rien n'est envoyé.** Le journal reste dans `.memoire/usage.jsonl`, sur ta machine, et ce dossier s'ignore lui-même dans Git. Il contient tes recherches en clair : supprime le dossier quand tu veux. Le réglage, lui, est dans Git : à plusieurs, chacun a son journal, préviens donc les autres. Une machine temporaire dans le cloud perd le sien avec elle. Le contrôle automatique de fin n'est pas compté, ni `grep`, ni un fichier ouvert directement.

## Toutes les commandes

`memoire aide` les liste. `--json` donne une réponse pour un programme avec `chercher`, `fiche`, `impact`, `liste`, `a-revoir`, `verifier`, `ou`, `projets`, `themes`, `vue`, `code` et `usage`. Pour cinq d'entre elles, [ce qui ne change pas](#ce-qui-ne-change-pas-en-1x) est promis.

De temps en temps, demande à ton IA : « traite `memoire a-revoir` ». Elle reprend les cinq notes les plus risquées, au lieu d'un audit complet.

**Celles qui écrivent des fichiers :** `installer`, `nouveau`, `valider`, `revu`, `construire`, `mettre-a-jour`, `audit --fait`, et `fin`, qui complète des en-têtes et corrige les chemins renommés. Les autres ne font que lire. `fin` ne met pas de date dans un fichier qui n'est pas une note, comme `CHANGELOG.md`. Aucune commande n'écrit dans une note qui n'est pas en UTF-8, car ses accents seraient perdus, ni dans un champ d'en-tête présent deux fois : `verifier` signale les deux cas.

## Un nom mal écrit par la dictée

« mem zéro » pour `mem0`, « torréfaxion » pour `torrefaction` : l'outil compare aussi les sons, et propose le nom proche, d'une note, d'un sujet ou d'un projet. Il ne remplace rien en silence, et il n'y a rien à enregistrer. Un surnom sans ressemblance ne se devine pas : ajoute-le dans `mots`, sous le bloc `[[projets]]` de l'arbre mère.

## Voir le projet entier

Une recherche répond à une question précise. Elle ne propose pas les notes du dossier `journal`, mais elle ne les tait pas : ceux qui sont plus récents que la réponse et qui emploient tes mots sont annoncés, quatre au plus, et le nombre des autres est dit. [Un compte rendu peut aussi désigner la règle qu'il touche](#dire-quelle-règle-un-compte-rendu-touche), et c'est plus sûr.

Un changement noté dans une autre note, sans lien vers la décision, n'est pas annoncé : les mots seuls le confondent trop souvent avec autre chose. Cherche alors avec `grep`, ou écris [`Touche [[decision]] : …`](#relier-une-mémoire-existante) dans cette note.

Tes comptes rendus sont dans un autre dossier, comme `reunions/` ? `memoire examiner` le voit et donne la ligne `journal = [...]` à mettre dans `memoire.toml`.

Elle montre aussi, au plus, deux lignes du code ou des réglages qui donnent une valeur sur le sujet (`MAX_ENVOI = 25`), car une note peut porter une ancienne valeur. L'outil ne dit pas qui a raison. Il laisse de côté les tests, les exemples et les traductions, et toute ligne qui ressemble à une clé ou à un mot de passe. Une valeur calculée, ou nommée avec d'autres mots que ta question, lui échappe.

`memoire vue` est à l'essai : [ce que cela veut dire](#ce-qui-est-à-lessai).

Pour un bilan, des priorités ou une stratégie, l'IA peut oublier un sujet qu'elle n'a pas pensé à chercher. Quatre niveaux, du plus court au plus long :

1. `ETAT.md`, lu au début de chaque conversation.
2. `memoire vue <sujet>` : un sujet, un dossier ou un registre, avec le résumé de chaque note.
3. `memoire vue` : le but, puis chaque grand sujet, en séparant ce qui est décidé, proposé, à trancher et écarté, et enfin ce qui est à revérifier ou à valider.
4. `memoire vue --max 1000` : la même chose sans abréger, pour un audit.

Rien n'est écrit à la main ni enregistré : la vue se calcule à partir des notes. Sa taille suit le nombre de sujets et de décisions en vigueur, pas le nombre de notes. Jusqu'à 60 décisions, règles, méthodes et questions, toutes sont résumées. Au-delà, chaque sujet résume les plus citées et nomme les autres. Dans un projet de 60 notes ou moins, chaque note est résumée, et les longues montrent leurs titres. Dans un registre de plusieurs centaines de lignes, elle dit combien il en reste et comment les voir. La première ligne donne la taille en tokens, et chaque sujet annonce la sienne avant que tu l'ouvres.

La vue range les notes par `sujets`, puis par dossier, puis par registre. Des notes sans sujet, toutes dans `decisions/`, finissent sous « Sans sujet » : quelques mots dans `sujets` suffisent à les ranger.

Depuis une couche ou l'arbre mère, `memoire vue` résume chaque projet relié, et `memoire vue <thème>` réunit ce thème dans tous les projets. `memoire --projet <nom> vue` ouvre un seul projet, même sans fichier ajouté chez lui.

## Limites connues

- L'outil ne lit comme notes que le Markdown, pas les pages HTML. `memoire examiner` le dit si la documentation est surtout écrite autrement (`.rst`, `.adoc`, `.org`).
- La recherche porte sur les mots, pas sur le sens : « TVA » ne trouve pas « taxes ». Donne les deux, « TVA ou taxes », et l'un suffit. Les mots d'une même famille se rapprochent seuls, comme « livrer » et « livraison », mais pas toujours. Ce rapprochement ne suffit jamais à présenter un résultat comme sûr. Quand aucune note ne réunit l'essentiel de la demande, l'outil le dit et montre les sujets du projet, pour que l'IA reformule.
- `README.md`, `AGENTS.md` et `ETAT.md` ne sont pas des notes. La recherche y renvoie si l'un d'eux réunit plus de mots demandés que toutes les notes.
- Une clé d'accès n'est reconnue que si elle a une forme connue (OpenAI, GitHub, AWS, Google, Slack, clé privée).
- Sans Git, `memoire fin` ne sait pas ce qui vient de changer : il dit chaque anomalie une fois par conversation. Il ne suit pas non plus les fichiers renommés, et ne peut pas écarter de l'index les notes que Git ignore.
- Deux notes qui donnent des chiffres contraires ne sont pas repérées sans `depend_de` ni `contredit`.
- Une phrase fausse sans preuve ni dépendance n'est pas détectée. `memoire verifier` dit combien de notes sont suivies : « 0 erreur » ne vaut que pour elles.
- Si une IA écrit une dépendance et change la note visée dans la même réponse, ce changement-là passe inaperçu.
- `valide_par` dit qui a validé, il ne le prouve pas. Pour un vrai verrou, protège la branche `main` et exige ta relecture.
- Les pages `index/communs/` se recalculent sur une machine qui a tous les projets. S'il en manque un, les anciennes pages sont gardées.
- Les tokens affichés sont estimés à 3,5 caractères par token.
