---
type: etude
resume: "Optimise automatiquement l’organisation d’un flux de travail représenté par du code."
maj: 2026-12-27
sujets: [évolution]
---
# AFlow

AFlow: Automating Agentic Workflow Generation, 2024. [arXiv 2410.10762](https://arxiv.org/abs/2410.10762)

**Question :** Comment trouver automatiquement un meilleur enchaînement d’appels, de contrôles et de synthèses ?

## Fonctionnement

Le flux est représenté par des nœuds appelant un modèle et des relations de contrôle. Une recherche arborescente propose des changements, exécute les variantes et réutilise scores et diagnostics pour guider l’exploration.

## Protocole

Les auteurs comparent les flux découverts sur six jeux d’évaluation et analysent le coût de leur utilisation avec des modèles de tailles différentes.

## Résultats des auteurs

Ils annoncent 5,7 % d’amélioration moyenne dans leur comparaison. Certains flux réduisent le coût d’utilisation d’un petit modèle, indépendamment du prix initial de recherche.

## Limites

L’économie de chaque exécution doit être rapportée au nombre d’appels employés pour découvrir le flux. Le risque de surajustement reste présent.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Estimer le nombre de tâches nécessaires pour amortir la recherche. Tester la meilleure variante sur une famille réservée avec outils et budget identiques.

## Liens

Logiciel : [[aflow-logiciel]]

À comparer : [[automated-design-of-agentic-systems]], [[darwin-godel-machine]], [[gepa]]
