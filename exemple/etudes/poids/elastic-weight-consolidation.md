---
type: etude
resume: "Protège sélectivement les paramètres jugés importants pour les tâches déjà apprises."
maj: 2026-12-27
sujets: [poids]
---
# Elastic Weight Consolidation

Overcoming catastrophic forgetting in neural networks, 2016. [arXiv 1612.00796](https://arxiv.org/abs/1612.00796)

**Question :** Peut-on conserver une compétence en limitant surtout les changements des paramètres qui lui importent ?

## Fonctionnement

Après entraînement, sauvegarder la valeur de référence des paramètres et estimer leur importance par une approximation diagonale de l’information de Fisher. Une pénalité quadratique pondérée limite ensuite le déplacement des paramètres importants.

## Protocole

Les auteurs étudient l’enchaînement de tâches sur MNIST et des jeux Atari. Ils comparent apprentissage séquentiel ordinaire et consolidation sélective.

## Résultats des auteurs

Les résultats montrent une réduction de l’oubli dans les configurations étudiées tout en permettant d’apprendre de nouvelles tâches.

## Limites

Une approximation diagonale ignore certaines dépendances. Une forte pénalité peut protéger l’ancien comportement au prix d’une mauvaise adaptation.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Balayer le coefficient de pénalité et trois ordres de tâches. Conserver la matrice des scores après chaque tâche et le coût mémoire des statistiques d’importance.

## Liens

À comparer : [[gradient-episodic-memory]], [[progressive-neural-networks]], [[self-instruct]]
