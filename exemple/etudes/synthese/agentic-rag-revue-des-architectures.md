---
type: etude
resume: "Classe les systèmes où un agent décide de la stratégie de recherche et peut la réviser."
maj: 2026-12-27
sujets: [synthèse]
---
# Agentic RAG, revue des architectures

Agentic Retrieval-Augmented Generation: A Survey on Agentic RAG, 2025. [arXiv 2501.09136](https://arxiv.org/abs/2501.09136)

**Question :** Quelles décisions distinguent une recherche pilotée par un agent d’une chaîne documentaire prédéterminée ?

## Fonctionnement

La revue étudie planification, utilisation d’outils, réflexion, sélection des sources et variantes à un ou plusieurs agents. Elle relie ces composants aux différentes étapes d’un traitement documentaire.

## Protocole

Les auteurs organisent les architectures et les usages publiés, puis analysent les difficultés d’évaluation, de coordination, de mémoire et de coût.

## Résultats des auteurs

Le texte fournit une grille pour localiser les décisions de l’agent et les comparer à celles d’une chaîne de recherche prédéfinie.

## Limites

Une classification de techniques ne démontre pas qu’un contrôleur adaptatif améliore chaque requête. Les budgets des systèmes recensés sont hétérogènes.

## Pour un système d'agents

Choisir les axes de comparaison avant les outils.

Test possible : Tracer le nombre de reformulations, l’utilité marginale de chaque consultation et le moment de l’arrêt. Tester aussi des questions simples qui devraient éviter toute boucle.

## Liens

À comparer : [[panorama-du-rag-pour-modeles-de-langue]], [[panorama-des-systemes-multi-agents-a-modeles-de-langue]], [[memory-in-the-age-of-ai-agents]]
