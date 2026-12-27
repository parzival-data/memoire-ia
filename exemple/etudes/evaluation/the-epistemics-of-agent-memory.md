---
type: etude
resume: "Demande si une bonne note de consolidation prédit le transfert réel d’une expérience."
maj: 2026-12-27
sujets: [évaluation]
---
# The Epistemics of Agent Memory

The Epistemics of Agent Memory: Measuring, and Governing, the Consolidation Decision in Long-Horizon LLM Agents, 2026. [arXiv 2609.33013](https://arxiv.org/abs/2609.33013)

**Question :** Une bonne note attribuée à une consolidation prédit-elle la réussite sur une tâche réelle ultérieure ?

## Fonctionnement

Les travaux traitent successivement segmentation, promotion à un niveau d’abstraction, création d’un banc doté d’un optimum connu et révision contrôlée des décisions. Un second dispositif examine la validité externe du score.

## Protocole

Le programme en quatre phases comprend ConsolidationBench puis une comparaison sur deux bancs avec 2 532 évaluations de réponse. La corrélation agrégée repose sur 12 points.

## Résultats des auteurs

Le score interne ne prédit pas le transfert dans ce test. Le coefficient de Spearman groupé vaut −0,24 avec un intervalle couvrant zéro. Les 2 532 réponses ne sont pas 2 532 points de corrélation indépendants.

## Limites

Cette absence de relation établie dans un petit ensemble de configurations ne prouve pas l’impossibilité de construire une meilleure métrique.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Choisir la politique à partir du score interne puis évaluer son classement sur des tâches futures tenues à part. Calculer l’incertitude par politique et par famille de tâches.

## Liens

À comparer : [[longmemeval]], [[locomo]], [[osworld]]
