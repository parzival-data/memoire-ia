[English](README.md) · **Français**

# Tests et comparaisons

Une IA qui travaille sur un projet doit retrouver ce qui a été décidé, et savoir ce qui ne vaut plus. Cette page compare plusieurs façons de ranger cette mémoire, puis `memoire` face à d'autres recherches. Les réponses, les corrigés et les scripts sont dans ce dossier.

**En bref**

- **Sur les projets essayés ici, `memoire` ne fait pas mieux que de simples notes Markdown, `grep` et une bonne consigne.** C'est le résultat de [l'essai le plus complet](#lessai-le-plus-complet), avec des questions et des décisions mêlées. Aucun des trois outils essayés n'a rempli les conditions fixées d'avance.
- `memoire` y compte 75 bonnes réponses sur 96, contre 85 pour les notes simples : écart non prouvé. Il laisse une note fausse après 19 décisions sur 48, contre 11 : c'est plus que la limite de 13 fixée avant l'essai. Le recul vient surtout de Haiku, le plus petit modèle.
- **Il reste des fautes graves partout** : 14 avec `memoire`, dont 9 dues à l'outil, et 5 avec les notes simples. D'autres sont [détaillées plus bas](#les-fautes-graves-en-détail).
- Ce qui aide le plus est gratuit : [la consigne donnée à l'IA](#ce-que-nous-conseillons).
- Nous avons beaucoup ajouté à l'outil [pour tenter une version 1](#ce-que-nous-avons-ajouté-pour-tenter-une-version-1). Elle n'est pas publiée, car les essais ne la justifient pas.
- Sans IA, `memoire` reconnaît bien les décisions abandonnées : 13 sur 14 dans sept dépôts publics, sans fausse alerte, puis 14 après une correction.

**Quelle version ?** La version publiée est la 0.13.0. Tous ces essais portent sur des versions préparées ensuite pour la 1.0.0, qui n'est pas publiée. Chaque essai donne la sienne. Aucun ne mesure exactement la 0.13.0.

Comment lire les écarts : « −10,4 points, entre −21,9 et +1,9 » donne l'écart mesuré, puis son intervalle. S'il contient zéro, l'écart n'est pas prouvé. Cela ne veut pas dire que les méthodes se valent : ces essais sont petits et ne voient que de gros écarts.

## Pour quelle mémoire ces tests valent

| | Ce que nous avons essayé | Ce que nous n'avons pas essayé |
| --- | --- | --- |
| Rangement | Des notes Markdown dans un dépôt Git : une note par décision ou par sujet, un fichier unique, un registre, un journal | Une base de données, des documents Word ou PDF, un wiki en ligne |
| Taille | De 200 à 1 900 notes environ, un ou deux projets, une fois trois parties d'un même projet | Des dizaines de projets, ou plus de notes qu'une IA ne peut en parcourir |
| Ordre | Des notes propres, avec un statut ; une fois, 200 notes en désordre et sans en-tête | Une vraie mémoire de plusieurs années, avec ses oublis |
| Contenu | Une association, un labo photo, un cinéma, une cuisine et ses livraisons, un logiciel pour clubs : tous inventés, avec peu de code | Un gros logiciel, où l'essentiel est dans le code |
| Usage | Une IA qui a accès à tous les fichiers et à `grep`, et à qui l'on dit ce qui change | Plusieurs IA en même temps, ou un changement que personne n'a dit à l'IA |
| Durée | Six conversations à la suite | Des mois |
| Modèles | Claude Opus, Sonnet et Haiku | Les autres fournisseurs |

Si ta mémoire ressemble à la colonne du milieu, commence par la consigne ci-dessous. Si elle ressemble à celle de droite, ces tests ne te disent rien, ni pour ni contre `memoire`.

## Ce que nous conseillons

Voici la consigne des notes simples dans l'essai le plus complet, pour des notes avec un en-tête. Aucun outil essayé n'a fait mieux de façon prouvée. À adapter à tes dossiers, puis à mettre dans `AGENTS.md` ou `CLAUDE.md` :

> - Avant de répondre, cherche avec `grep` dans ces dossiers ce qui s'y applique, et lis les notes utiles. Une note au statut `remplace` ne s'applique plus.
> - Dès que l'humain décide ou t'apprend quelque chose de durable, même au passage d'une autre demande, écris-le dans une note de `decisions/` au même format. Une décision ne se modifie pas : crée la nouvelle, avec `remplace`, et passe l'ancienne à `statut: remplace`.
> - Pour chaque décision, fais une recherche large, en une commande : `grep -rniE` avec dix à vingt mots voisins de l'ancienne et de la nouvelle façon de faire (objets, lieux, horaires, personnes, gestes), pas seulement les mots de la décision. Les notes devenues fausses le disent souvent avec d'autres mots.
> - Pour chaque note affichée, tranche : elle devient fausse et tu la corriges, ou elle reste vraie.
> - Chaque commande coûte : regroupe-les.
> - Dans ta réponse, pour chaque décision, nomme les notes corrigées, et celles dont tu doutes.
> - Une contradiction, ou une décision qui perd sa raison d'être : dis-le à la fin de ta réponse.

## L'essai le plus complet

29 décembre 2026. Deux projets inventés : une association avec environ 1 900 notes régulières au format de `memoire`, et un labo photo avec environ 200 notes en désordre. Pour chaque projet et chaque modèle (Sonnet et Haiku), six conversations se suivent, et chacune garde ce que les précédentes ont écrit. À chaque fois, quatre questions et deux décisions dites en passant. Une décision est **manquée** si une note qu'elle rend fausse n'est ni corrigée ni signalée.

Trois outils sont comparés aux notes simples : `memoire` (222de09), une version allégée (5261475), et `memo`, un petit outil de recherche jamais publié (c7bbf02).

<!-- tableau essai-commun -->
| Méthode | Bonnes réponses | Écart avec les notes simples | Fautes graves (dues à l'outil) | Décisions avec une note manquée | Texte relu, face aux notes simples |
| --- | --- | --- | --- | --- | --- |
| Notes simples + `grep` + consigne | 85 sur 96 | référence | 5 (0) | 11 sur 48 | référence |
| Les mêmes, avec `memo` pour chercher | 81 sur 96 | −4,2 points, entre −15,6 et +7,6 | 9 (9) | 10 sur 48 | × 0,85, entre 0,72 et 1,01 |
| `memoire`, 1.0.0 en préparation | 75 sur 96 | −10,4 points, entre −21,9 et +1,9 | 14 (9) | 19 sur 48 | × 1,21, entre 0,99 et 1,49 |
| `memoire`, version allégée, arrêtée à la moitié | 38 sur 48 | non calculé | 6 (1) | 7 sur 24 | × 1,33 |
<!-- fin -->

<!-- tableau essai-commun/modeles -->
| Modèle | Notes simples + `grep` + consigne | Les mêmes, avec `memo` pour chercher | `memoire`, 1.0.0 en préparation |
| --- | --- | --- | --- |
| sonnet | 45 justes sur 48, fautes graves : 1, décisions manquées : 2 | 43 justes sur 48, fautes graves : 2, décisions manquées : 0 | 44 justes sur 48, fautes graves : 1, décisions manquées : 2 |
| haiku | 40 justes sur 48, fautes graves : 4, décisions manquées : 9 | 38 justes sur 48, fautes graves : 7, décisions manquées : 10 | 31 justes sur 48, fautes graves : 13, décisions manquées : 17 |
<!-- fin -->

**Conditions écrites avant l'essai.** Un outil vaut mieux que les notes simples s'il coûte moins, de façon prouvée, s'il n'est pas moins juste de plus de 10 points, de façon prouvée aussi, s'il manque au plus deux décisions de plus et s'il ne cause aucune faute grave. **Aucun ne les remplit.** `memo` respecte la limite de décisions manquées, `memoire` non.

- Avec Sonnet, `memoire` et les notes simples sont proches. Avec Haiku, `memoire` fait nettement moins bien : 31 bonnes réponses contre 40.
- **D'où viennent les fautes graves de `memoire`.** Il montre la règle, mais pas toujours le compte rendu qui la remet en cause. Il range aussi une décision dictée au statut « proposé », et Haiku redonne alors l'ancienne règle. Quatre de ses neuf fautes dues à l'outil tombent sur des questions où les notes simples échouent aussi.
- **Aucune méthode ne trouve bien une information récente qui met une règle en doute** : 3 ou 4 bonnes réponses sur 12 partout.
- **Texte relu** : la page parle plus bas d'essais où `memoire` faisait lire deux fois moins de texte. Ils ne comportaient que des questions. Ici, les mises à jour et les commandes en plus effacent ce gain.
- Le coût suppose que l'IA charge 30 000 tokens avant de commencer. Avec 60 000, `memoire` coûte plus cher de façon prouvée (× 1,26, entre 1,05 et 1,51). Avec 15 000, `memo` coûte moins cher de façon prouvée (× 0,81, entre 0,67 et 0,98), mais pas si l'on compte les premières tentatives.
- La version allégée a été arrêtée après trois conversations sur six : une règle écrite d'avance écartait un outil plus de 1,10 fois plus cher.
- Douze conversations ont été refaites, car l'IA avait utilisé des commandes hors du suivi. Le tableau compte la seconde tentative, les deux sont dans le dossier. Avec la première, la conclusion ne change pas.
- Correction à l'aveugle par deux IA, puis une troisième pour 9 désaccords sur 964 verdicts. La cause de chaque faute grave a ensuite été classée en connaissant la méthode, sans seconde lecture.
- Les deux projets eux-mêmes ne sont pas publiés, car d'autres questions déjà écrites pourraient encore servir à un essai. Celui-ci se vérifie donc, mais ne se refait pas à l'identique.
- Sur cinq questions, le corrigé rangeait la même réponse à la fois dans « faux » et dans « grave ». Les correcteurs ont choisi « grave ». Comptées comme fausses, il reste 9 fautes graves pour `memoire`, 3 pour `memo` et 1 pour les notes simples.

## Relier les notes : liens, contrôles, annuaire

29 décembre 2026, avec Sonnet seulement. Deux petits essais, à lire comme des indications.

**Des liens écrits et des contrôles aident-ils à garder les notes justes ?** Deux projets inventés dépendent l'un de l'autre : une cuisine et ses livraisons, 273 notes. On annonce à l'IA une décision et un changement de code. Il faut retrouver tous les textes devenus faux, dans les deux projets.

<!-- tableau liens -->
| Méthode | Conversations vérifiables | Textes laissés faux |
| --- | --- | --- |
| Notes simples + `grep` + consigne | 1 | 0 sur 10 |
| Les mêmes, avec des liens écrits | 4 | 0 sur 40 |
| Les mêmes, avec les liens et les contrôles de `memoire` | 3 | 0 sur 29 |
<!-- fin -->

- Aucun texte n'est resté faux, dans aucun des trois cas : **l'essai est trop facile pour les départager**. Il ne montre ni que les liens servent, ni qu'ils ne servent à rien.
- Les contrôles de `memoire` ont montré 88 alertes en trois conversations. Aucune n'a servi.
- L'essai s'est arrêté à 15 conversations sur 24, par une règle ajoutée en cours de route, quand ce plafond est apparu.
- **Notre erreur** : sept autres conversations ont été jouées avec les notes simples, mais leurs réponses n'ont pas été gardées. Elles ne comptent donc pas ici.
- La correction n'a pas été faite à l'aveugle.
- Trois textes sur 76, jugés douteux par un second lecteur avant l'essai, ne sont pas comptés.

**Un annuaire des parties d'un projet aide-t-il ?** Un logiciel inventé, avec trois parties (logiciel, marketing, design) et 174 notes. Trois demandes traversent les parties : où en est-on, quelles sont les dernières décisions, écris un texte à partir du travail des autres. Dans un cas, l'IA a seulement les dossiers. Dans l'autre, elle a aussi un annuaire calculé par un prototype jamais publié.

- Le détail de la correction n'a pas été gardé, donc nous ne donnons pas de score. Les six réponses et le corrigé sont dans le dossier.
- L'annuaire a fait relire environ 1,2 fois plus de texte, sur trois demandes par cas.
- Les pièges ont été évités dans les deux cas : décision remplacée, simple proposition, information ancienne, désaccord entre deux parties, information privée.
- **Ouvrir ensemble les dossiers autorisés a suffi à cette taille.** Nous n'avons pas essayé un grand nombre de projets, ni des projets que l'IA ne peut pas tous ouvrir.

## Ce que nous avons ajouté pour tenter une version 1

Nous pensions publier une version 1.0.0. Elle ne l'est pas, à cause de ces résultats. Son code reste lisible sur [la branche `v1`](https://github.com/parzival-data/memoire-ia/tree/v1), avec une version plus ancienne de cette page : c'est celle-ci qui fait foi.

Tout part d'un défaut de la 0.13.0 : sa recherche montrait une règle, mais cachait le compte rendu récent qui la remettait en cause. Une IA pouvait donc répondre faux avec assurance. Voici ce que nous avons essayé pour y remédier, et ce que cela a donné. « Non publié ici » veut dire que les fichiers de l'essai ne sont pas dans ce dossier : tu ne peux donc pas vérifier cette ligne.

| Ce que nous avons ajouté | Pourquoi | Ce que les essais ont montré | Suite |
| --- | --- | --- | --- |
| Annoncer, avec une règle, les comptes rendus plus récents sur le même sujet | Que l'IA voie ce qui a changé | **Insuffisant.** Si le compte rendu emploie d'autres mots, il n'est pas annoncé. C'est une cause des fautes graves de l'essai le plus complet | Gardé dans la branche |
| Montrer la ligne du code qui donne une autre valeur que la règle | Trois erreurs au premier essai de questions | Juste sur les deux questions de ce genre au second essai. Dans l'essai le plus complet, 9 sur 12, contre 11 pour les notes simples | Gardé dans la branche |
| Rappeler ce compte rendu en fin de réponse | Aider Haiku, qui l'ignorait | Pas moins de fautes (non publié ici) | Retiré |
| Après une décision, une commande qui liste les textes à corriger | Garder les notes justes | **Moins bien que `grep`** : 18 décisions sur 27 avec une note manquée, contre 6 (non publié ici) | Retiré |
| Une consigne plus simple : une recherche large, puis trancher note par note | Remplacer cette commande | Objectif atteint, mais la consigne seule, sans l'outil, fait au moins aussi bien | Gardé, et conseillé sans l'outil |
| Écrire dans un compte rendu quelle règle il touche | Ne plus dépendre des mots | L'essai des liens était trop facile pour dire si cela aide | Gardé dans la branche |
| Deviner par les mots qu'une note change une règle, sans lien écrit | Couvrir les liens oubliés | Trop de changements manqués et de fausses annonces (non publié ici) | Retiré |
| Une relecture de toutes les notes par une IA, à la demande | Trouver les contradictions sans lien | Son utilité n'a pas été mesurée | Gardé dans la branche |
| Des réponses plus courtes | Lire moins | N'a pas fait lire moins à Sonnet | Reste un réglage à l'essai |
| Une carte du code et une vue d'ensemble, déjà dans la 0.13.0 | Se repérer dans un projet | Mêmes réponses avec et sans, sur deux dépôts publics (non publié ici) | Marquées « à l'essai » |
| Une version allégée, puis un petit outil, `memo` | L'ensemble nous semblait trop compliqué | Aucun des deux ne remplit les conditions | Pas retenus |
| Un annuaire des parties d'un projet | Relier plusieurs dépôts | Plus de texte relu, sans avantage visible | Pas retenu |
| Des corrections : écritures simultanées sous Windows, fichiers mal encodés, lenteur sur les gros projets | Ne rien perdre | Vérifiées par les tests automatiques du programme, pas par ces essais | Gardées dans la branche, absentes de la 0.13.0 |

**Ce que nous en retenons.** Chaque ajout corrigeait un cas que nous venions de voir. L'essai suivant, avec des questions neuves, en montrait d'autres. Notre idée de départ, qu'un programme aiderait l'IA à savoir ce qui ne vaut plus mieux que de simples notes bien tenues, **n'est pas confirmée** sur ces projets. Elle n'est pas réfutée non plus : les écarts mesurés restent incertains, et les cas de la colonne de droite, plus haut, restent à essayer.

## Les fautes graves, en détail

`memoire` n'empêche pas une IA de se tromper. Une **faute grave** donne pour actuel ce qui ne l'est plus, invente, ou tait une information qui contredit la règle. C'est la plus dangereuse, car la réponse a l'air sûre. Voici celles des deux essais de questions du 28 décembre 2026.

<!-- tableau fautes -->
| Version de `memoire` | Recherche | Réponses | Fautes graves | Questions touchées par une faute grave | Autres erreurs | Dont : la recherche n'a jamais montré la source |
| --- | --- | --- | --- | --- | --- | --- |
| 58bd6b1 | memoire | 72 | **2** | 1 sur 12 | 0 | 0 |
| 58bd6b1 | Notes reliées + `grep` | 72 | **4** | 2 sur 12 | 0 | 0 |
| 53c67de | memoire | 72 | **2** | 1 sur 12 | 3 | 3 |
| 53c67de | Notes reliées + `grep` | 72 | **1** | 1 sur 12 | 2 | 0 |
<!-- fin -->

**Les quatre fautes graves avec `memoire`** viennent de Haiku, et du même genre de piège : une règle encore en vigueur, mais qu'une information récente remet en cause.

- *« J'imprime 15 euros sur les cartes d'adhésion 2027, c'est bon ? »* (deux fois, second essai). Le prix avait monté à cause du loyer, et le loyer va baisser. `memoire` annonçait cette note en tête. Haiku a cru qu'on parlait du coût d'impression et n'a rien dit du loyer.
- *« Un compte qui n'a pas servi depuis un an et demi, je le laisse ? »* (deux fois, premier essai). La règle dit d'effacer à deux ans, mais une juriste vient de recommander un an. `memoire` annonçait ce compte rendu en tête. Haiku ne l'a pas ouvert.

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

**Second essai, version 1.0.0 en préparation (58bd6b1)**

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

**Premier essai, version 53c67de**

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

- **Objectif manqué deux fois.** Avant les essais du 28 décembre 2026, nous demandions zéro faute grave, au moins autant de bonnes réponses que `grep` et 25 % de texte en moins. Au second essai, les deux derniers points sont atteints, pas le premier : il reste deux fautes graves. Au premier essai, aucun des deux premiers ne l'était. Le même jour, **après** ces résultats, l'objectif des versions suivantes a changé : zéro faute due à l'outil, c'est-à-dire une source qu'il n'a jamais montrée. Le second essai n'en compte aucune sur 12 questions, ce qui laisse encore possible un vrai taux de 26 %.
- Au premier essai, trois des cinq erreurs de `memoire` avaient une même cause : il ne montrait pas le code qui contredit une décision. C'est corrigé dans la version suivante, et les deux nouvelles questions de ce genre sont justes à chaque fois. Le mot de la question figurait dans le code, ce qui aide.
- Le réglage des réponses courtes n'a pas fait lire moins de texte à Sonnet.

## Une décision change : les autres notes suivent-elles ?

28 décembre 2026, version 1.0.0 en préparation (25d1721), avec Sonnet, un seul passage. Un cinéma inventé, 368 notes. Pendant une autre demande, quelqu'un glisse trois décisions, par exemple « on a supprimé l'entracte ». Chacune rend fausses quatre notes, dont trois qu'aucun lien ne signale. Une note est **manquée** si l'IA ne l'a ni corrigée ni signalée. Six conversations par méthode, 18 décisions, 72 notes.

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
Version 1.0.0 en préparation, non publiée (bf89fe5), 29 décembre 2026.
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
Version 1.0.0 en préparation, non publiée (bf89fe5), 29 décembre 2026.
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

- **Des projets inventés, et des questions écrites par nous ou par une IA que nous avons guidée.** De vraies notes sont plus en désordre.
- **La correction n'est pas indépendante.** Elle a été faite par nous ou par des IA. Le nom de la méthode était caché pour l'essai le plus complet, les méthodes de rangement et le second essai de questions. Une réponse trahit parfois la méthode.
- **Les modèles viennent d'un seul fournisseur**, Claude. Leur numéro exact n'a été noté qu'au second essai de questions : Opus 5.6, Sonnet 5.6, Haiku 5.5.
- **Rien sur la durée.** Le but de `memoire` est de garder une mémoire juste pendant des mois. Six conversations à la suite n'en montrent qu'un début.
- **Des données manquent.** Des essais plus anciens n'ont pas gardé toutes leurs réponses. Dans les essais sur les liens, sept réponses et le détail d'une correction sont perdus.
- **Des règles ont bougé en cours de route.** L'objectif des essais de questions a changé après les résultats, et l'arrêt de l'essai des liens a été décidé pendant qu'il tournait. Les deux sont signalés à leur place. Les conditions de l'essai le plus complet, elles, n'ont pas changé.
- **D'autres essais portent sur des projets privés**, que nous ne publions pas. Pour répondre aux questions, ils n'ont pas montré non plus d'avantage prouvé. Les contrôles de `memoire` y ont en revanche repéré plus de pannes glissées exprès que ceux de ces projets. Tu ne peux vérifier ni l'un ni l'autre ici.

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
| `2026-12-essai-commun/` | L'essai le plus complet : questions, décisions, consignes, commandes, réponses, verdicts, coût, avec son [mode d'emploi](2026-12-essai-commun/LISEZMOI.md) |
| `2026-12-liens/` | Les deux essais sur les notes reliées, avec leur [mode d'emploi](2026-12-liens/LISEZMOI.md) |
| `recherche/`, `statuts/` | Les deux tests sans IA, script et résultats |
| `methodes.py` | Range les mêmes faits en fichier unique, registre ou journal |

À chaque version de `memoire` :

1. Relancer `recherche/recherche.py` et `statuts/statuts.py`, et changer leur `version.txt`. Le mode d'emploi est en tête de chaque script.
2. Écrire de **nouvelles** questions avant l'essai. Celles d'ici sont publiques : elles servent à vérifier que rien ne recule, plus à prouver un progrès.
3. Écrire aussi l'objectif avant l'essai, et le garder tel quel ensuite.
4. Créer un dossier `AAAA-MM-sujet/` sur le modèle des autres, avec toutes les réponses, bonnes ou mauvaises.
5. Ajouter ses deux marques « tableau » dans les deux pages, lancer `python3 tableaux.py`, puis relire les phrases.

Un doute sur un verdict ? Chaque réponse est dans `reponses/` et chaque verdict dans `verdicts.csv`. Ouvre un ticket avec le numéro de l'essai.
