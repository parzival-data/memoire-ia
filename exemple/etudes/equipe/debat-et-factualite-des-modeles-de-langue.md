---
type: etude
resume: "Étudie la révision collective de réponses obtenues indépendamment."
maj: 2026-12-27
sujets: [équipe]
---
# Débat et factualité des modèles de langue

Improving Factuality and Reasoning in Language Models through Multiagent Debate, 2023. [arXiv 2305.14325](https://arxiv.org/abs/2305.14325)

**Question :** Des réponses initiales indépendantes deviennent-elles plus fiables une fois exposées à la critique de plusieurs agents ?

## Fonctionnement

Plusieurs instances produisent d’abord une réponse. Chaque instance consulte ensuite les propositions des autres et les réévalue pendant plusieurs tours. La décision agrège les réponses finales.

## Protocole

Les expériences portent notamment sur raisonnement mathématique, tâches stratégiques et précision factuelle. Le nombre d’agents et de tours varie.

## Résultats des auteurs

Les auteurs rapportent des améliorations sur plusieurs tâches et des corrections apparues pendant la discussion.

## Limites

Les agents peuvent partager les mêmes erreurs ou se rallier à une réponse initialement minoritaire et fausse. L’accord ne mesure pas la vérité.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Comparer vote indépendant puis débat à budget égal. Compter les changements de faux vers vrai et de vrai vers faux en permutant l’ordre des réponses.

## Liens

À comparer : [[metagpt]], [[autogen]], [[multi-agent-debate-mad]]
