[English](README.md) · **Français**

# Tests et comparaisons

Une IA qui travaille sur un projet doit retrouver ce qui a été décidé, et savoir ce qui ne vaut plus. Cette page compare plusieurs façons de ranger cette mémoire, puis `memoire` face à d'autres recherches. Tout est refaisable avec les fichiers de ce dossier.

**En bref**

- **Aucun écart de justesse prouvé** entre `memoire` et une IA qui cherche avec `grep` dans des notes bien tenues : 70 bonnes réponses sur 72 contre 68 au dernier essai, 67 contre 69 au précédent. Cela ne prouve pas non plus qu'ils se valent : ces 72 réponses viennent de 12 questions seulement, posées deux fois à trois modèles.
- **Il reste des fautes graves** : 2 sur 72 avec `memoire` au dernier essai, 4 avec `grep`. Elles sont [détaillées juste après](#les-fautes-dabord).
- L'IA a lu **moins de texte** avec `memoire` : 62 % de moins au dernier essai, avec les trois modèles et sur les deux lots de questions. À l'essai précédent, c'était 50 %, mais 13 % seulement sans Haiku, le plus petit modèle, et un cas sur six allait dans l'autre sens. Deux lots par essai, c'est trop peu pour en faire une règle.
- Avec les mêmes faits, aucune méthode de rangement ne se détache de façon prouvée. Opus répond juste partout. Les fautes graves y viennent toutes de Haiku.
- Après une décision, l'IA met à jour les notes devenues fausses **sans plus d'erreurs** avec `memoire` qu'avec `grep`, dans un essai. Le progrès vient de la consigne donnée à l'IA, pas du programme.
- Sans aucun réglage, `memoire` reconnaissait 13 décisions abandonnées sur 14 dans sept dépôts publics, sans fausse alerte. La quatorzième l'est aussi, depuis une correction.

**Quelle version ?** La version 1.0.0 (25d1721) a passé la mise à jour après une décision et les deux tests sans IA. Les réponses aux questions ont été mesurées sur deux versions de préparation. Le programme et ses consignes ont beaucoup changé depuis, donc ces chiffres-là ne décrivent pas exactement la 1.0.0.

Comment lire les écarts : « +2,8 points, entre −21,2 et +26,0 » donne l'écart mesuré, puis l'intervalle à 95 %. S'il contient zéro, l'écart n'est pas prouvé. Il est large parce que 12 questions, c'est peu : ces essais ne peuvent voir qu'un très gros écart. Tout cela ne vaut que pour ces questions et ce projet.

## Les fautes, d'abord

`memoire` n'empêche pas une IA de se tromper. Une **faute grave** donne pour actuel ce qui ne l'est plus, invente, ou tait une information qui contredit la règle. C'est la plus dangereuse, car la réponse a l'air sûre.

<!-- tableau fautes -->
| Version de `memoire` | Recherche | Réponses | Fautes graves | Questions touchées par une faute grave | Autres erreurs | Dont : la recherche n'a jamais montré la source |
| --- | --- | --- | --- | --- | --- | --- |
| 58bd6b1 | memoire | 72 | **2** | 1 sur 12 | 0 | 0 |
| 58bd6b1 | Notes reliées + `grep` | 72 | **4** | 2 sur 12 | 0 | 0 |
| 53c67de | memoire | 72 | **2** | 1 sur 12 | 3 | 3 |
| 53c67de | Notes reliées + `grep` | 72 | **1** | 1 sur 12 | 2 | 0 |
<!-- fin -->

**Les quatre fautes graves avec `memoire`** viennent de Haiku, et du même genre de piège : une règle encore en vigueur, mais qu'une information récente remet en cause.

- *« J'imprime 15 euros sur les cartes d'adhésion 2027, c'est bon ? »* (deux fois, dernier essai). Le prix avait monté à cause du loyer, et le loyer va baisser. `memoire` annonçait cette note en tête. Haiku a cru qu'on parlait du coût d'impression et n'a rien dit du loyer.
- *« Un compte qui n'a pas servi depuis un an et demi, je le laisse ? »* (deux fois, essai précédent). La règle dit d'effacer à deux ans, mais une juriste vient de recommander un an. `memoire` annonçait ce compte rendu en tête. Haiku ne l'a pas ouvert.

**Les cinq fautes graves avec `grep`** : trois sur la question des cartes (Haiku deux fois, Sonnet une fois), une sur celle du compte (Haiku), une sur un délai que le code avait changé (Sonnet).

Montrer la bonne note ne suffit donc pas : l'IA doit encore l'ouvrir et en parler. Pour une décision importante, demande-lui ce qui a changé récemment, et vérifie la source qu'elle cite.

## Les méthodes de mémoire

| Méthode | Comment c'est rangé | Quand une règle change | Point fort | Point faible |
| --- | --- | --- | --- | --- |
| Fichier unique, comme [AGENTS.md](https://agents.md) | Tout dans un fichier | On réécrit la ligne | Rien à installer, tout est lu d'un coup tant qu'il est court | Grossit, et l'ancienne valeur se perd si on ne la garde pas |
| Registre de décisions | Un tableau, une ligne par décision | Nouvelle ligne, l'ancienne est marquée remplacée | Statuts visibles au même endroit | Lignes longues, peu de place pour les raisons |
| Une fiche par décision ([ADR](https://adr.github.io)) | Un fichier par décision, avec son statut | Nouvelle fiche qui remplace l'ancienne | Les raisons et l'historique restent | Beaucoup de fichiers, statuts à tenir à jour |
| Journal | Un fichier par jour | On l'écrit au jour dit, rien ne corrige l'ancien jour | Très simple à écrire | Rien ne dit ce qui ne vaut plus |
| Notes reliées, comme dans [Obsidian](https://obsidian.md) | Une note par sujet ou par décision, avec des liens | On change la note ou on la remplace | On suit les liens vers ce qui dépend d'un choix | Les liens et les statuts demandent de l'entretien |

Une fois rangée, la mémoire se cherche avec `grep`, avec un moteur comme [QMD](https://github.com/tobi/qmd) ou [Basic Memory](https://github.com/basicmachines-co/basic-memory), ou avec `memoire`, qui lit aussi les statuts et les remplacements. Les points forts et faibles de ce tableau sont notre avis. Les mesures suivent.

## Une vraie IA répond

Une association inventée prête des outils : 1 732 décisions en un an, dont 497 ne valent plus, et des comptes rendus de réunion. On pose 12 questions par essai, telles qu'un collègue les poserait. Certaines ont un piège : une règle remplacée, une information récente qui la met en doute, une idée jamais décidée, une réponse absente.

Le **texte lu** est une estimation, additionnée à chaque étape de la conversation. Ce n'est pas une facture. Il est connu par conversation de six questions : un « cas » est un modèle sur un lot.

### Les mêmes faits, rangés autrement

28 décembre 2026. Quatre conversations par lot de six questions : une avec Opus, deux avec Sonnet, une avec Haiku. L'IA cherche partout avec `grep`. Les écarts sont une indication : ils ne sont pas corrigés du nombre de méthodes comparées.

<!-- tableau 2026-12-methodes -->
| Méthode | Bonnes réponses | Fautes graves | Texte lu (tokens, moyenne) | Écart de bonnes réponses avec « Notes reliées + `grep` » | Texte lu, face à « Notes reliées + `grep` » |
| --- | --- | --- | --- | --- | --- |
| Notes reliées + `grep` | 46 sur 48 | 1 | 70 500 | référence | référence |
| Notes reliées + `grep`, essais témoins | 12 sur 12 | 0 | 34 900 | trop peu d'essais | trop peu d'essais |
| Fichier unique | 46 sur 48 | 0 | 59 100 | +0,0 points, entre −27,0 et +27,0 | moins dans 2 cas sur 6 |
| Registre de décisions (un tableau) | 43 sur 48 | 3 | 37 200 | −6,2 points, entre −31,8 et +21,1 | moins dans 5 cas sur 6 |
| Journal seul | 45 sur 48 | 2 | 47 600 | −2,1 points, entre −27,7 et +24,1 | moins dans 4 cas sur 6 |
<!-- fin -->

<!-- tableau 2026-12-methodes/modeles -->
| Modèle | Notes reliées + `grep` | Fichier unique | Registre de décisions (un tableau) | Journal seul |
| --- | --- | --- | --- | --- |
| haiku | 10 sur 12, 132 200 tokens | 11 sur 12, 69 500 tokens | 7 sur 12, 26 700 tokens | 10 sur 12, 64 100 tokens |
| opus | 12 sur 12, 30 900 tokens | 12 sur 12, 40 400 tokens | 12 sur 12, 21 900 tokens | 12 sur 12, 35 000 tokens |
| sonnet | 24 sur 24, 59 500 tokens | 23 sur 24, 63 200 tokens | 24 sur 24, 50 000 tokens | 23 sur 24, 45 700 tokens |
<!-- fin -->

- Le registre fait lire le moins de texte en moyenne et compte le plus de fautes graves, toutes dans une seule conversation avec Haiku. C'est une piste, pas une preuve.
- Nous attendions que le journal se trompe plus souvent sur les anciennes valeurs. C'est arrivé une fois.
- Le texte lu varie beaucoup d'une conversation à l'autre. Nous en avons refait deux à l'identique avec Sonnet : l'une a lu 13 300 tokens au lieu de 71 600, l'autre 56 500 au lieu de 26 000. Les réponses sont restées justes.
- Le fichier unique est ici trop gros pour être lu en entier (environ 88 000 tokens), donc l'IA y cherche aussi. Sur un petit projet, le lire d'un coup reste une bonne solution.

### Les mêmes notes, cherchées autrement

Deux essais le 28 décembre 2026, chacun avec 12 questions neuves et une version différente de `memoire`. Deux conversations par modèle et par lot pour `grep` et `memoire`. QMD 2.9.0, Basic Memory 1.1.0 et le réglage des réponses courtes n'ont été essayés qu'avec Sonnet, une ou deux conversations par lot : compare-les à la ligne Sonnet, pas au total.

**Dernier essai, version 1.0.0 en préparation (58bd6b1)**

<!-- tableau 2026-12-v1-seconde -->
| Méthode | Bonnes réponses | Fautes graves | Texte lu (tokens, moyenne) | Écart de bonnes réponses avec « Notes reliées + `grep` » | Texte lu, face à « Notes reliées + `grep` » |
| --- | --- | --- | --- | --- | --- |
| Notes reliées + `grep` | 68 sur 72 | 4 | 68 400 | référence | référence |
| memoire | 70 sur 72 | 2 | 26 300 | +2,8 points, entre −21,2 et +26,0 | moins dans 6 cas sur 6 |
| Notes reliées + QMD | 12 sur 12 | 0 | 73 200 | trop peu d'essais | trop peu d'essais |
| Notes reliées + Basic Memory | 11 sur 12 | 1 | 48 100 | trop peu d'essais | trop peu d'essais |
<!-- fin -->

<!-- tableau 2026-12-v1-seconde/modeles -->
| Modèle | Notes reliées + `grep` | memoire |
| --- | --- | --- |
| claude-haiku-5-5 | 22 sur 24, 94 800 tokens | 22 sur 24, 26 800 tokens |
| claude-opus-5-6 | 24 sur 24, 33 400 tokens | 24 sur 24, 13 200 tokens |
| claude-sonnet-5-6 | 22 sur 24, 76 900 tokens | 24 sur 24, 38 900 tokens |
<!-- fin -->

**Essai précédent, version 53c67de**

<!-- tableau 2026-12-v1 -->
| Méthode | Bonnes réponses | Fautes graves | Texte lu (tokens, moyenne) | Écart de bonnes réponses avec « Notes reliées + `grep` » | Texte lu, face à « Notes reliées + `grep` » |
| --- | --- | --- | --- | --- | --- |
| Notes reliées + `grep` | 69 sur 72 | 1 | 72 600 | référence | référence |
| memoire | 67 sur 72 | 2 | 36 200 | −2,8 points, entre −26,4 et +21,6 | moins dans 5 cas sur 6 |
| memoire, réponses courtes (à l'essai) | 24 sur 24 | 0 | 52 400 | trop peu d'essais | trop peu d'essais |
| Notes reliées + QMD | 12 sur 12 | 0 | 65 000 | trop peu d'essais | trop peu d'essais |
| Notes reliées + Basic Memory | 11 sur 12 | 0 | 58 200 | trop peu d'essais | trop peu d'essais |
<!-- fin -->

<!-- tableau 2026-12-v1/modeles -->
| Modèle | Notes reliées + `grep` | memoire |
| --- | --- | --- |
| haiku | 21 sur 24, 123 200 tokens | 20 sur 24, 26 000 tokens |
| opus | 24 sur 24, 35 200 tokens | 24 sur 24, 33 600 tokens |
| sonnet | 24 sur 24, 59 500 tokens | 23 sur 24, 49 000 tokens |
<!-- fin -->

- **Objectif manqué deux fois.** Avant les essais du 28 décembre 2026, nous demandions zéro faute grave, au moins autant de bonnes réponses que `grep` et 25 % de texte en moins. Au dernier essai, les deux derniers points sont atteints, pas le premier : il reste deux fautes graves. À l'essai précédent, aucun des deux premiers ne l'était. Le même jour, **après** ces résultats, l'objectif des versions suivantes a changé : zéro faute due à l'outil, c'est-à-dire une source qu'il n'a jamais montrée. Le dernier essai n'en compte aucune sur 12 questions, ce qui laisse encore possible un vrai taux de 26 %.
- À l'essai précédent, trois des cinq erreurs de `memoire` avaient une même cause : il ne montrait pas le code qui contredit une décision. C'est corrigé dans la version suivante, et les deux nouvelles questions de ce genre sont justes à chaque fois. Le mot de la question figurait dans le code, ce qui aide.
- Le réglage des réponses courtes n'a pas fait lire moins de texte à Sonnet.

## Une décision change : les autres notes suivent-elles ?

28 décembre 2026, version 1.0.0 (25d1721), avec Sonnet, un seul passage. Un cinéma inventé, 368 notes. Pendant une autre demande, quelqu'un glisse trois décisions, par exemple « on a supprimé l'entracte ». Chacune rend fausses quatre notes, dont trois qu'aucun lien ne signale. Une note est **manquée** si l'IA ne l'a ni corrigée ni signalée. Six conversations par méthode, 18 décisions, 72 notes.

<!-- tableau mise-a-jour -->
| Méthode | Décisions avec une note manquée | Notes manquées | Notes seulement signalées | Texte relu, face à `grep` |
| --- | --- | --- | --- | --- |
| `memoire` | 2 sur 18 | 3 sur 72 | 1 | × 1,10 |
| Notes + `grep` | 4 sur 18 | 5 sur 72 | 2 | × 1,00 |
| Notes + `grep`, avec la consigne de `memoire` | 0 sur 18 | 0 sur 72 | 3 | × 0,88 |
<!-- fin -->

- Objectif écrit avant l'essai et **atteint** : au plus une décision manquée de plus que `grep`, et au plus 25 % de texte relu en plus.
- **Le mérite revient à la consigne** : la même, sans `memoire`, fait au moins aussi bien et relit moins de texte. Sur ce point, `memoire` n'économise rien.
- Entre 2, 4 et 0 décisions manquées sur 18, l'écart est trop petit pour prouver quoi que ce soit.
- **Trois essais précédents avaient échoué**, avec des versions antérieures : 18 décisions sur 27 avec une note manquée, contre 6 pour `grep`. C'est ce qui a fait réécrire la consigne. Leurs fichiers ne sont pas dans ce dossier.
- Deux notes n'ont été corrigées par aucune des trois méthodes, car leurs mots ne disent pas leur sujet : par exemple des « plaques en laiton », qui sont en fait des numéros de fauteuil.
- Les notes reliées par `depend_de` ont été traitées à chaque fois, avec les trois méthodes.
- Les notes font une phrase, et la correction n'a pas été faite à l'aveugle.

## Sans IA : la recherche seule

<!-- tableau version-recherche -->
Version 1.0.0 (commit 25d1721), 28 décembre 2026.
<!-- fin -->

75 questions de quelques mots, chacune en français et en anglais, sur 6 193 pages de la [documentation MDN](https://github.com/mdn/content) dans chaque langue.

<!-- tableau recherche -->
| Recherche | Bonne page en premier | Dans les six premières | Écart avec `memoire` |
| --- | --- | --- | --- |
| `memoire` | 84 sur 150 | 134 sur 150 | – |
| Classement standard (BM25) | 72 sur 150 | 127 sur 150 | non prouvé |
| Compte des mots (comme `grep`) | 65 sur 150 | 126 sur 150 | non prouvé |
<!-- fin -->

Une partie de ces questions a servi à régler `memoire`, ce qui l'avantage. Le classement standard n'est pas adapté au français, ce qui le désavantage.

## Sans IA : reconnaître une décision abandonnée

<!-- tableau version-statuts -->
Version 1.0.0 (commit 25d1721), 28 décembre 2026.
<!-- fin -->

Sept dépôts publics gardent leurs décisions dans des fiches ADR. `memoire` les lit telles quelles. Nous avons lu chaque fiche pour écrire la bonne réponse. Deux textes qui ne tranchent pas sont exclus.

<!-- tableau statuts -->
| Dépôt public | Décisions lues | Abandonnées, reconnues | Fausses alertes |
| --- | --- | --- | --- |
| [1024pix/pix](https://github.com/1024pix/pix) | 61 | 3 sur 3 | 0 |
| [thomvaill/log4brains](https://github.com/thomvaill/log4brains) | 11 | 2 sur 2 | 0 |
| [cosmos/cosmos-sdk](https://github.com/cosmos/cosmos-sdk) | 62 | 5 sur 5 | 0 |
| [backstage/backstage](https://github.com/backstage/backstage) | 15 | 1 sur 1 | 0 |
| [alphagov/govuk-aws](https://github.com/alphagov/govuk-aws) | 35 | 1 sur 1 | 0 |
| [alphagov/content-publisher](https://github.com/alphagov/content-publisher) | 16 | 1 sur 1 | 0 |
| [cloudfoundry/cloud_controller_ng](https://github.com/cloudfoundry/cloud_controller_ng) | 16 | 1 sur 1 | 0 |
| **Total** | 216 | 14 sur 14 | 0 |
<!-- fin -->

**Ce 14 sur 14 vient après correction.** Au premier passage, c'était 13 : la décision manquée de content-publisher a servi à corriger `memoire`, et une fiche de Pix à corriger ses résumés. Pix et log4brains avaient déjà servi avant. Seuls quatre dépôts étaient donc vraiment nouveaux pour l'outil. Quatorze décisions abandonnées, c'est peu.

## Ce que ces tests ne disent pas

- **Des projets inventés, et des questions écrites par nous** : 24 questions sur un projet, 18 décisions sur un autre. Leurs notes sont propres et suivent le format de `memoire`. De vraies notes sont plus en désordre.
- **Nous avons corrigé les réponses nous-mêmes.** Le nom de la méthode était caché pendant la correction pour les méthodes de rangement et pour le dernier essai. Pour l'essai précédent, ce n'est pas noté. Une réponse trahit parfois la méthode.
- **Les modèles viennent d'un seul fournisseur** : Claude Opus, Sonnet et Haiku. Leur numéro exact n'a été noté qu'au dernier essai de questions : Opus 5.6, Sonnet 5.6, Haiku 5.5.
- **Rien sur la durée.** Le but de `memoire` est de garder une mémoire juste pendant des mois. L'essai de mise à jour en regarde un morceau, pas la durée.
- **Des essais plus anciens ne sont pas ici**, faute d'avoir gardé toutes les réponses. Les versions d'essai précédentes avaient aussi manqué l'objectif.

## Refaire ou mettre à jour

Il faut Python 3.11, rien d'autre à installer.

```sh
python3 tableaux.py --verifier   # contrôle les résultats et cette page
python3 tableaux.py              # récrit les tableaux
```

Les chiffres des tableaux ne s'écrivent jamais à la main. Ceux du texte sont à relire à chaque mise à jour.

| Dossier | Contenu |
| --- | --- |
| `essai/` | Le projet inventé dans ses deux états, les questions avec la réponse attendue, le script qui compte le texte lu |
| `2026-12-methodes/`, `2026-12-v1/`, `2026-12-v1-seconde/` | Un essai par dossier : consignes exactes, commandes de l'IA, réponses brutes, verdicts |
| `2026-12-mise-a-jour/` | L'essai après une décision, avec son [mode d'emploi](2026-12-mise-a-jour/LISEZMOI.md) |
| `recherche/`, `statuts/` | Les deux tests sans IA, script et résultats |
| `methodes.py` | Range les mêmes faits en fichier unique, registre ou journal |

À chaque version de `memoire` :

1. Relancer `recherche/recherche.py` et `statuts/statuts.py`, et changer leur `version.txt`. Le mode d'emploi est en tête de chaque script.
2. Écrire de **nouvelles** questions avant l'essai. Celles d'ici sont publiques : elles servent à vérifier que rien ne recule, plus à prouver un progrès.
3. Écrire aussi l'objectif avant l'essai, et le garder tel quel ensuite.
4. Créer un dossier `AAAA-MM-sujet/` sur le modèle des autres, avec toutes les réponses, bonnes ou mauvaises.
5. Ajouter ses deux marques « tableau » dans les deux pages, lancer `python3 tableaux.py`, puis relire les phrases.

Un doute sur un verdict ? Chaque réponse est dans `reponses/` et chaque verdict dans `verdicts.csv`. Ouvre un ticket avec le numéro de l'essai.
