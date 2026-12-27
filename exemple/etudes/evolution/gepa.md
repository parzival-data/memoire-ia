---
type: etude
resume: "Optimise des composants textuels par réflexion sur les traces et sélection de candidats complémentaires."
maj: 2026-12-27
sujets: [évolution]
---
# GEPA

GEPA: Reflective Prompt Evolution Can Outperform Reinforcement Learning, 2025. [arXiv 2507.19457](https://arxiv.org/abs/2507.19457)

**Question :** Comment convertir des diagnostics détaillés en instructions plus efficaces avec peu d’exécutions de validation ?

## Fonctionnement

Recueillir entrées, sorties et diagnostics des modules. Un modèle propose une mutation textuelle après examen des traces. Les candidats intéressants sur différentes instances forment un front de Pareto qui alimente les itérations suivantes.

## Protocole

Comparaison sur six tâches à GRPO et à des optimiseurs de consignes comme MIPROv2. Le nombre de trajectoires est étudié en plus des scores.

## Résultats des auteurs

Les auteurs rapportent un avantage moyen de 6 % sur GRPO et jusqu’à 35 fois moins de trajectoires dans leurs comparaisons. Le rapport maximal ne s’applique pas uniformément.

## Limites

Le coût d’un retour détaillé et la longueur des appels de réflexion peuvent varier fortement entre méthodes.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Séparer optimisation, validation et test final par famille de tâches. Tenir un budget total de jetons, conserver toutes les instructions candidates et mesurer les régressions par sous-groupe.

## Liens

Logiciel : [[gepa-logiciel]]

À comparer : [[alphaevolve]], [[aflow]], [[automated-design-of-agentic-systems]]
