---
type: etude
resume: "Adapte la décomposition d’une requête aux capacités des agents disponibles."
maj: 2026-12-27
sujets: [planification]
---
# Agent-Oriented Planning

Agent-Oriented Planning in Multi-Agent Systems, 2024. [arXiv 2410.02189](https://arxiv.org/abs/2410.02189)

**Question :** Comment allouer une tâche quand les experts n’ont pas tous accès aux mêmes outils ?

## Fonctionnement

Un méta-agent identifie les sous-problèmes et associe chacun à une compétence. Le dispositif estime la faisabilité de cette distribution et permet de réviser les sous-tâches problématiques avant d’agréger les réponses.

## Protocole

Les auteurs comparent leur méthode à des stratégies mono-agent et à des approches de planification pour plusieurs agents.

## Résultats des auteurs

La planification qui tient compte des compétences apporte des gains dans les configurations évaluées.

## Limites

Une description déclarative de rôle peut surestimer les capacités effectives et ignorer la charge ou la disponibilité des outils.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Retirer un outil à un spécialiste après répartition. Mesurer détection de la défaillance, nombre de réaffectations et couverture finale des exigences.

## Liens

À comparer : [[react]], [[selfgoal]], [[graph-of-thoughts]]
