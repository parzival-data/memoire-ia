---
type: etude
resume: "Constitue un corpus de démonstrations humaines pour apprendre à piloter un appareil depuis ses écrans."
maj: 2026-12-27
sujets: [évaluation]
---
# Android in the Wild

Android in the Wild: A Large-Scale Dataset for Android Device Control, 2023. [arXiv 2307.10088](https://arxiv.org/abs/2307.10088)

**Question :** Comment mesurer le transfert d’une politique de contrôle mobile entre instructions, applications et versions d’Android ?

## Fonctionnement

Les épisodes associent consigne en langage naturel, écrans successifs et actions effectuées. Les découpages isolent plusieurs formes de nouveauté, dont demandes, applications et versions de la plateforme.

## Protocole

Les auteurs annoncent environ 715 000 épisodes, 30 000 instructions distinctes, huit types d’appareils et quatre versions Android de 10 à 13. Deux agents servent de références.

## Résultats des auteurs

Le travail fournit des mesures selon les types de généralisation et montre l’intérêt d’évaluer séparément les changements d’interface et les nouvelles demandes.

## Limites

Reproduire l’action enregistrée n’est pas toujours équivalent à atteindre le but. Plusieurs gestes peuvent être fonctionnellement valides.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Comparer l’accord avec la démonstration et la réussite réelle sur un émulateur réinitialisé. Introduire une résolution inédite puis une application nouvelle pour isoler les deux difficultés.

## Liens

À comparer : [[osworld]], [[webarena]], [[longmemeval]]
