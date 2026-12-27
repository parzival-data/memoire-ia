---
type: etude
resume: "Associe un générateur paramétrique à une mémoire documentaire indexée."
maj: 2026-12-27
sujets: [recherche]
---
# RAG (Lewis et coll.)

Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks, 2020. [arXiv 2005.11401](https://arxiv.org/abs/2005.11401)

**Question :** Comment combiner plusieurs passages documentaires avec les prédictions d’un générateur entraîné ?

## Fonctionnement

Le récupérateur dense sélectionne des passages. Un générateur conditionne ses prédictions sur ces passages. RAG-Sequence marginalise sur un document pour la séquence complète, RAG-Token autorise une contribution variable à chaque jeton.

## Protocole

Les auteurs entraînent et évaluent le système sur des questions ouvertes, de la génération et de la vérification de faits, dont FEVER. Ils examinent le remplacement de l’index.

## Résultats des auteurs

La recherche améliore plusieurs tâches riches en connaissances et un changement d’index peut modifier les faits accessibles sans réentraînement complet.

## Limites

La présence du bon passage ne garantit pas sa prise en compte. Le dispositif ne gère pas à lui seul l’apprentissage d’une préférence au fil des sessions.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Remplacer un corpus daté par sa nouvelle version en gardant les poids constants. Mesurer rappel des preuves, exactitude de la réponse et fidélité au passage cité.

## Liens

À comparer : [[knn-lm]], [[replug]], [[retro]]
