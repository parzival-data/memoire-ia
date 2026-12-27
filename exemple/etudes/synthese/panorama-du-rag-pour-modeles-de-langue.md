---
type: etude
resume: "Suit la progression des chaînes simples de recherche augmentée vers des architectures modulaires."
maj: 2026-12-27
sujets: [synthèse]
---
# Panorama du RAG pour modèles de langue

Retrieval-Augmented Generation for Large Language Models: A Survey, 2023. [arXiv 2312.10997](https://arxiv.org/abs/2312.10997)

**Question :** Quelle étape de la chaîne documentaire faut-il modifier quand la réponse finale n’utilise pas la bonne source ?

## Fonctionnement

Le texte distingue recherche élémentaire, variantes avancées et systèmes modulaires. Il situe les transformations de requêtes, les traitements avant et après recherche et les techniques d’intégration de preuves dans la génération.

## Protocole

Les auteurs organisent les méthodes publiées par composant, tâche et mesure et discutent des directions de recherche ouvertes.

## Résultats des auteurs

La synthèse permet de classer une intervention selon l’étape à laquelle elle modifie la chaîne de traitement.

## Limites

Une architecture modulaire augmente le nombre de variantes et les possibilités d’interactions. La revue ne fournit pas un classement universel des composants récents.

## Pour un système d'agents

Choisir les axes de comparaison avant les outils.

Test possible : Instrumenter un système de référence puis substituer un seul composant à la fois. Noter le premier endroit où la preuve utile est absente, déclassée ou contredite.

## Liens

À comparer : [[panorama-des-systemes-multi-agents-a-modeles-de-langue]], [[agentic-rag-revue-des-architectures]], [[quarante-ans-d-architectures-cognitives]]
