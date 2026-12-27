---
type: etude
resume: "Améliore un générateur dont les paramètres internes sont inaccessibles en entraînant son mécanisme de recherche."
maj: 2026-12-27
sujets: [recherche]
---
# REPLUG

REPLUG: Retrieval-Augmented Black-Box Language Models, 2023. [arXiv 2301.12652](https://arxiv.org/abs/2301.12652)

**Question :** Comment améliorer la récupération des documents d’un générateur dont les paramètres sont inaccessibles ?

## Fonctionnement

Le récupérateur sélectionne plusieurs textes qui sont fournis séparément avec l’entrée au modèle figé. Les prédictions sont combinées selon les scores de recherche. Une variante aligne ces scores sur l’utilité observée des documents.

## Protocole

Les auteurs étudient la modélisation de langue et des tâches de connaissances avec plusieurs générateurs dont les paramètres ne sont pas ajustés.

## Résultats des auteurs

L’entraînement du récupérateur améliore les mesures de certains modèles figés dont GPT-3 dans l’étude.

## Limites

Le protocole de combinaison peut nécessiter un accès aux probabilités de sortie et plusieurs appels par demande. Toutes les interfaces ne l’autorisent pas.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Évaluer un récupérateur fixe puis entraîné avec le même générateur. Contrôler le nombre de documents, les appels et la performance lorsqu’aucun passage utile n’existe.

## Liens

À comparer : [[retro]], [[knn-lm]], [[rewrite-retrieve-read]]
