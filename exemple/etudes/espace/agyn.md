---
type: etude
resume: "Étudie une organisation d’agents reproduisant plusieurs fonctions d’une équipe logicielle."
maj: 2026-12-27
sujets: [espace]
---
# Agyn

Agyn: A Multi-Agent System for Team-Based Autonomous Software Engineering, 2026. [arXiv 2602.01465](https://arxiv.org/abs/2602.01465)

**Question :** Quels aspects d’une organisation logicielle humaine sont réutilisables par une équipe d’agents de développement ?

## Fonctionnement

Des agents spécialisés analysent, documentent, développent et révisent dans des environnements séparés. Les échanges suivent des étapes qui débouchent sur un changement de code et une revue itérative.

## Protocole

Le système, développé pour des usages de production selon les auteurs, est évalué a posteriori sur 500 tâches de SWE-bench et comparé à des agents seuls de capacité similaire.

## Résultats des auteurs

Les auteurs rapportent 72,2 % de tâches résolues dans cette configuration. Le score concerne l’organisation complète, ses outils et les modèles choisis.

## Limites

Sans contrôle strict du volume de travail, on ne peut pas attribuer l’intégralité de la différence à la répartition des rôles.

## Pour un système d'agents

Distinguer coordination des intentions, édition concurrente et validation du résultat fusionné.

Test possible : Sur les mêmes tickets, retirer la revue ou la phase de spécification à tour de rôle. Comparer tests réussis, coût par ticket, réouvertures et temps de coordination.

## Liens

À comparer : [[confucius-code-agent]], [[openhands-plateforme-experimentale]], [[caid]]
