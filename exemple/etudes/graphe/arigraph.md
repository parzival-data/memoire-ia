---
type: etude
resume: "Relie des épisodes vécus et des faits sur le monde pour guider la planification d’un agent."
maj: 2026-12-27
sujets: [graphe]
---
# AriGraph

AriGraph: Learning Knowledge Graph World Models with Episodic Memory for LLM Agents, 2024. [arXiv 2407.04363](https://arxiv.org/abs/2407.04363)

**Question :** Comment relier un fait utile à l’épisode qui l’a révélé pour mieux choisir la prochaine action ?

## Fonctionnement

Les observations alimentent un graphe sémantique mis à jour en cours d’exploration. Les épisodes restent reliés aux faits qui en sont extraits. L’agent Ariadne retrouve ces deux formes de mémoire pour construire puis réviser un plan.

## Protocole

Les auteurs étudient des jeux textuels interactifs exigeant plusieurs étapes et des questions statiques nécessitant plusieurs passages de raisonnement.

## Résultats des auteurs

Ils observent une amélioration face aux autres mémoires testées dans les jeux et des résultats compétitifs en questions multi-sauts.

## Limites

Une observation incomplète peut transformer une hypothèse sur le monde en fait durable. Le coût d’extraction augmente avec les événements.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Déplacer un objet après son observation. Vérifier si l’agent peut expliquer son ancienne position et agir sur la nouvelle sans parcourir tout le journal.

## Liens

À comparer : [[hipporag]], [[graphrag]], [[magma]]
