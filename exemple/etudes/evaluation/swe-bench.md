---
type: etude
resume: "Évalue la capacité à transformer un ticket réel en correction intégrée dans une base de code."
maj: 2026-12-27
sujets: [évaluation]
---
# SWE-bench

SWE-bench: Can Language Models Resolve Real-World GitHub Issues?, 2023. [arXiv 2310.06770](https://arxiv.org/abs/2310.06770)

**Question :** Un modèle sait-il réparer un problème de dépôt à partir d’un ticket tout en préservant les fonctionnalités existantes ?

## Fonctionnement

Chaque instance associe un état du dépôt, un signalement et des tests issus du changement de référence. Une proposition de correctif est appliquée puis évaluée sur les tests qui doivent être réparés et sur ceux qui doivent continuer à passer.

## Protocole

La publication originale recense 2 294 problèmes dans 12 dépôts Python, avec des modèles commerciaux et une variante spécialisée SWE-Llama.

## Résultats des auteurs

Le meilleur résultat du protocole originel est de 1,96 % pour Claude 2. C’est un repère de départ historique à distinguer des versions Lite, Verified ou Pro.

## Limites

Les tests ne couvrent pas toutes les exigences implicites. Un correctif passant les tests peut comporter des effets secondaires.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Conserver l’image du dépôt, les tests et la version du sous-ensemble. Noter séparément installation, localisation, application du correctif, résolution et non-régression.

## Liens

Logiciel : [[swe-bench-logiciel]]

À comparer : [[agentbench]], [[webarena]], [[comembench]]
