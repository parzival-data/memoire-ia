---
type: etude
resume: "Encadre l’ampleur des modifications d’une politique entraînée par renforcement."
maj: 2026-12-27
sujets: [poids]
---
# Proximal Policy Optimization

Proximal Policy Optimization Algorithms, 2017. [arXiv 1707.06347](https://arxiv.org/abs/1707.06347)

**Question :** Comment réexploiter un lot d’expériences sans éloigner excessivement la nouvelle politique de celle qui les a produites ?

## Fonctionnement

Échantillonner avec la politique précédente, estimer les avantages puis calculer un rapport de probabilités entre versions. La variante écrêtée limite le gain de l’objectif pour les changements trop grands. Les paramètres sont ajustés sur plusieurs mini-lots.

## Protocole

Tests sur locomotion simulée et jeux Atari. Plusieurs variantes de l’objectif et méthodes de gradient de politique servent de références.

## Résultats des auteurs

Les auteurs rapportent un compromis favorable entre efficacité en expérience, simplicité et durée dans ces contextes.

## Limites

L’écrêtage de l’objectif n’impose pas une limite absolue au déplacement de toutes les probabilités. La récompense reste déterminante.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Varier seuil d’écrêtage et nombre de passages sur les données. Suivre divergence de politique, effondrement de la diversité et score hors distribution.

## Liens

À comparer : [[playing-atari-with-deep-reinforcement-learning]], [[deep-reinforcement-learning-from-human-preferences]], [[toolformer]]
