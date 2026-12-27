---
type: etude
resume: "Apprend à reformuler une question pour améliorer la recherche d’un lecteur figé."
maj: 2026-12-27
sujets: [recherche]
---
# Rewrite-Retrieve-Read

Query Rewriting for Retrieval-Augmented Large Language Models, 2023. [arXiv 2305.14283](https://arxiv.org/abs/2305.14283)

**Question :** La reformulation de la requête suffit-elle à améliorer un système dont le lecteur reste inchangé ?

## Fonctionnement

Un modèle reformule la demande avant la recherche. Les passages trouvés alimentent un lecteur dont les paramètres restent fixes. Un reformulateur plus petit peut être entraîné à partir du retour sur la réponse finale.

## Protocole

Les expériences concernent des questions ouvertes et à choix multiples et comparent la recherche directe à des variantes de réécriture.

## Résultats des auteurs

Les auteurs constatent des gains sur les approches de départ lorsque la réécriture rapproche la requête des éléments présents dans les sources.

## Limites

Un bon résultat moyen peut masquer l’effacement d’une contrainte négative, d’une date ou d’un nom rare par reformulation.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Conserver la question source et les variantes. Vérifier la préservation des contraintes explicites avant comparaison du rappel des preuves et de la réponse finale.

## Liens

À comparer : [[replug]], [[retro]], [[rag-lewis-et-coll]]
