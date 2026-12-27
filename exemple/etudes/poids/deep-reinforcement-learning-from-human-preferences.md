---
type: etude
resume: "Apprend une fonction de récompense à partir de comparaisons humaines de comportements."
maj: 2026-12-27
sujets: [poids]
---
# Deep Reinforcement Learning from Human Preferences

Deep reinforcement learning from human preferences, 2017. [arXiv 1706.03741](https://arxiv.org/abs/1706.03741)

**Question :** Combien d’information peut-on transmettre à un agent en comparant des extraits de comportements deux par deux ?

## Fonctionnement

Présenter de courts extraits par paires. Entraîner un prédicteur de préférence qui attribue une valeur aux comportements. Mettre à jour la politique à l’aide de ce prédicteur et solliciter de nouvelles comparaisons quand l’agent évolue.

## Protocole

Les expériences couvrent jeux Atari et locomotion de robots simulés avec des retours portant sur une petite fraction des interactions.

## Résultats des auteurs

Les auteurs montrent l’acquisition de comportements complexes avec une supervision humaine parcimonieuse dans les environnements étudiés.

## Limites

La récompense apprise peut favoriser des comportements artificiels qui trompent le prédicteur. L’accord entre évaluateurs doit être mesuré séparément.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Tenir de côté des paires annotées par d’autres personnes. Vérifier si l’amélioration du score prédit reste corrélée aux préférences indépendantes après plusieurs mises à jour.

## Liens

À comparer : [[playing-atari-with-deep-reinforcement-learning]], [[toolformer]], [[proximal-policy-optimization]]
