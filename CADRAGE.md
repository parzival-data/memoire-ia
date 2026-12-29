# Cadrage : un outil de mémoire plus simple

Écrit le 29/12/2026, avant tout code. Cette branche est un essai à part : elle ne change rien à `main` ni à `v1`.

## La question de départ

Faut-il un programme, ou seulement des notes bien rangées et quelques phrases de consigne ?

Nos essais répondent déjà à moitié. Après une décision dite en passant, une consigne de quelques phrases avec `grep`, sans aucun outil, a manqué 0 décision sur 18, pour 0,88 fois le coût de `grep` avec l'ancienne consigne. Le même travail avec l'outil complet a manqué 2 décisions, pour 1,10 fois ce coût (projet inventé de 368 notes, 6 séances par cas, un seul modèle). Pour les recherches, l'outil complet affiche moins de texte mais demande plus d'étapes, et nous n'avons mesuré aucune économie sur le coût total.

**La référence à battre est donc « notes simples + la consigne courte ».** Un programme n'a de raison d'être que s'il coûte moins de tokens qu'elle, à justesse égale.

## Où partent les tokens

À chaque étape (chaque commande que l'IA lance), tout ce qui est déjà dans la conversation est relu : la charge fixe (consignes du système, des outils et du projet), puis tout ce qui a été affiché depuis le début.

Sur les 18 séances de notre dernier essai, avec une charge fixe de 30 000 tokens, **73 à 76 % du coût vient de la charge fixe multipliée par le nombre d'étapes**. Le texte affiché par les recherches ne pèse qu'un quart.

Trois leviers, par ordre d'effet :

1. **Le nombre d'étapes.** Une étape coûte 15 000 à 60 000 tokens relus avant même d'afficher quoi que ce soit. Afficher 2 000 tokens de plus pour éviter une étape est presque toujours gagnant.
2. **Le texte chargé d'office** (fichiers de consigne du projet). 1 000 tokens chargés d'office coûtent 1 000 tokens par étape, pendant toute la conversation.
3. **Le texte affiché**, qui reste ensuite jusqu'à la fin. C'est le seul levier sur lequel l'outil complet agit, et le plus faible.

L'outil complet ajoute des étapes (chercher, puis fiche, puis lire ; créer, puis impact, puis revu, puis vérifier) et du texte chargé d'office. Il joue donc contre les deux premiers leviers.

## Ce qui ne demande aucun programme

- **Une consigne courte**, celle qui a gagné l'essai : chercher large en une commande, corriger ou signaler chaque note touchée, regrouper les commandes, nommer dans la réponse ce qui a été corrigé et ce qui reste douteux.
- **Un budget pour le texte chargé d'office** : le fichier de consigne dit où chercher et ne contient pas l'état du projet, qui se lit à la demande.
- **Une décision remplacée le dit elle-même**, dans son propre texte, pour qu'une recherche tombe dessus.
- **L'audit se demande à une IA**, quand on le veut. Une simple demande sur des notes simples a retrouvé 16 ou 17 erreurs sur 17 dans nos relevés.

## Ce que le programme essaie d'apporter

Une seule chose : **répondre en une étape là où `grep` en demande deux ou trois** (chercher, puis ouvrir les fichiers, puis vérifier s'il existe plus récent).

`memo "mots de la question"` affiche d'un coup :

- les passages entiers les plus proches de la question, avec leur fichier, leur ligne et leur date, dans une limite de taille ;
- **toujours** les notes les plus récentes qui parlent du même sujet, même mal classées. La seule faute grave que nous avons mesurée chez l'outil complet est de montrer une décision sans dire qu'une note plus récente la contredit ;
- la liste des autres fichiers trouvés et non affichés. Le programme ne dit jamais qu'il n'y a rien d'autre.

Plusieurs questions passent dans la même commande. D'autres dossiers (un autre projet) peuvent être ajoutés à la recherche.

Le programme est un seul fichier Python, sans installation ni dépendance, sans index gardé sur le disque. Il lit des notes Markdown telles qu'elles sont : aucun format n'est imposé.

## Gardé, supprimé

| | Sort | Pourquoi |
|---|---|---|
| Notes Markdown, une par sujet | gardé | lisibles par toute IA, avec ou sans terminal |
| Recherche qui reformule peu et répond en une fois | gardé, réduit à une commande | seul gain possible : moins d'étapes |
| Alerte « il existe plus récent » | gardé, rendu systématique | c'est la faute grave mesurée |
| Recherche dans plusieurs projets | gardé, sous la forme d'une liste de dossiers | utile, et presque gratuit |
| En-tête obligatoire, types, statuts contrôlés | supprimé | l'outil lit ce qu'il trouve ; un en-tête aide mais n'est pas exigé |
| `fiche`, `lire`, `vue`, `code` | supprimé | chaque commande est une étape de plus |
| `nouveau`, `impact`, `revu`, `valider` | supprimé | la consigne seule fait aussi bien, pour moins cher |
| `verifier` et les contrôles de cohérence | supprimé | **perte réelle**, voir plus bas |
| `index/` calculé, pages de lexique | supprimé | à recalculer, source de conflits entre branches |
| Preuves suivies dans le code, registres en tableau, couches, arbre mère | supprimé | hors du but de cette branche |
| Programme compilé, installeurs, action GitHub | supprimé | un fichier à copier suffit pour l'essai |

## Ce qu'on perd, dit clairement

- **Les contrôles de cohérence.** L'outil complet repère par script, presque sans tokens, une grande part des incohérences glissées dans des notes. Ici, il n'y a plus de contrôle automatique : la cohérence repose sur la consigne et sur un audit demandé à une IA. Si cette perte se voit dans les essais (plus de notes fausses laissées), c'est un motif d'abandon.
- **Les liens déclarés entre notes** (`depend_de`), qui n'ont jamais été manqués dans nos essais. Un en-tête qui en contient reste lisible, mais rien ne les suit.
- **La validation des décisions par un humain** comme étape contrôlée. Il reste la mention de qui a décidé, écrite par l'IA.

## But chiffré

Mesure : tokens relus cumulés sur toute la conversation, lus dans les journaux réels des essais, pour des charges fixes de 15 000, 30 000 et 60 000. Jamais la seule taille des réponses.

Face à « notes simples + consigne courte » :

- recherches : coût au plus **0,85** fois la référence ;
- séances avec décisions : coût au plus **1,00** fois la référence ;
- justesse : pas plus de réponses fausses ni de décisions manquées que la référence, et **aucune faute grave due à l'outil**.

Le plafond est bas, et il faut le savoir d'avance : le gain ne peut venir que des étapes de recherche en moins, et chercher dans les notes n'est qu'une part d'une séance de travail.

## Ce qui ferait abandonner

- Recherches à plus de **0,95** fois la référence au premier essai avec de vraies IA : une seule reprise est permise, avec une cause trouvée dans les journaux. Toujours au-dessus de 0,95 ensuite : arrêt.
- Une faute grave due à l'outil qui revient après correction : arrêt.
- Plus de décisions manquées que la référence, au-delà d'une de plus sur 18 : arrêt.

Arrêt veut dire : la conclusion écrite ici sera « pas de programme, la consigne et l'organisation suffisent », avec les chiffres, échec compris.

## Ce que changer coûterait

- Pour un projet qui a déjà des notes Markdown : copier un fichier, remplacer le paragraphe de consigne. Aucune note à convertir.
- Pour un projet qui utilise l'outil complet : ses notes restent lisibles telles quelles. Il perd ses contrôles, ses index calculés et ses commandes ; ses fichiers de consigne sont à raccourcir.
- Retour en arrière : supprimer le fichier.

## Limites connues avant de commencer

Essais sur des projets inventés ou sur des copies, peu de séances, estimation du coût depuis les journaux. Le jugement final est fait ailleurs, sur des questions que cette branche ne voit pas.
