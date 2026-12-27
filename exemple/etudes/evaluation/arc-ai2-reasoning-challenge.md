---
type: etude
resume: "Évalue le raisonnement sur des questions scolaires qui résistent à une recherche textuelle simple."
maj: 2026-12-27
sujets: [évaluation]
---
# ARC, AI2 Reasoning Challenge

Think you have Solved Question Answering? Try ARC, the AI2 Reasoning Challenge, 2018. [arXiv 1803.05457](https://arxiv.org/abs/1803.05457)

**Question :** Comment isoler des questions scientifiques auxquelles une simple recherche lexicale répond difficilement ?

## Fonctionnement

Une collection de questions scientifiques à choix multiples est divisée selon la réussite de méthodes de recherche et de cooccurrence. Un corpus de phrases scientifiques accompagne la tâche pour étudier la récupération d’indices.

## Protocole

Le jeu initial contient 7 787 questions. Les auteurs comparent plusieurs approches neuronales sur les ensembles facile et difficile.

## Résultats des auteurs

Le sous-ensemble difficile résiste aux modèles de référence de la publication et fournit un test pour la sélection et la combinaison des connaissances.

## Limites

La difficulté dépend des méthodes qui ont servi au filtrage. Ce banc scolaire est distinct d’ARC-AGI et ne mesure pas la mémoire entre sessions.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Comparer le modèle sans documents, avec documents retrouvés puis avec preuve fournie. Corriger l’ordre des réponses pour contrôler les préférences de position.

## Liens

À comparer : [[swe-bench]], [[agentbench]], [[gatemem]]
