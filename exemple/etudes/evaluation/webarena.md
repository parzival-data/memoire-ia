---
type: etude
resume: "Teste la réalisation d’objectifs sur des sites web interactifs dont on peut contrôler l’état final."
maj: 2026-12-27
sujets: [évaluation]
---
# WebArena

WebArena: A Realistic Web Environment for Building Autonomous Agents, 2023. [arXiv 2307.13854](https://arxiv.org/abs/2307.13854)

**Question :** Comment mesurer la réussite réelle d’une opération web lorsque plusieurs parcours différents conduisent au bon état final ?

## Fonctionnement

Des sites complets reproduisent commerce, forum, développement collaboratif et gestion de contenu. Des outils et des manuels sont disponibles. Un agent observe, décide et agit jusqu’à la fin du scénario, puis un évaluateur examine le résultat.

## Protocole

La version initiale compare agents de langue et humains sur des tâches web qui admettent plusieurs suites d’actions correctes.

## Résultats des auteurs

Le meilleur agent GPT-4 de l’article atteint 14,41 % de réussite de bout en bout contre 78,24 % pour les humains dans cette configuration historique.

## Limites

Les versions d’interface, l’état initial et les autorisations font partie de la tâche. Une évolution du site peut invalider un ancien résultat.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Restaurer le même instantané avant chaque essai. Distinguer erreurs d’interprétation du but, localisation des contrôles, exécution et vérification de l’état final.

## Liens

Logiciel : [[webarena-logiciel]]

À comparer : [[osworld]], [[agentbench]], [[swe-bench]]
