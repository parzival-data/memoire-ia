---
type: etude
resume: "Décompose et ajuste un objectif de haut niveau à partir des progrès observés."
maj: 2026-12-27
sujets: [planification]
---
# SelfGoal

SelfGoal: Your Language Agents Already Know How to Achieve High-level Goals, 2024. [arXiv 2406.04784](https://arxiv.org/abs/2406.04784)

**Question :** Comment un agent peut-il rendre un but abstrait opérationnel lorsque les retours du monde sont rares ?

## Fonctionnement

Le dispositif développe un arbre de buts, identifie les branches pertinentes à l’état courant puis reformule le contexte de décision. Les interactions suivantes permettent de poursuivre ou d’affiner la décomposition.

## Protocole

Le travail étudie des environnements compétitifs, coopératifs et à retour différé, avec peu d’indications humaines détaillées.

## Résultats des auteurs

Les auteurs observent une amélioration du comportement des agents de langue dans plusieurs catégories de tâches.

## Limites

Une décomposition plausible peut orienter l’agent vers des sous-objectifs faciles mais peu liés au but réel.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Conserver l’objectif final dans un évaluateur distinct. Introduire une sous-tâche séduisante mais inutile et mesurer le délai avant révision du plan.

## Liens

À comparer : [[react]], [[agent-oriented-planning]], [[graph-of-thoughts]]
