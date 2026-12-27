---
type: etude
resume: "Contraint les mises à jour de poids grâce à un échantillon de tâches antérieures."
maj: 2026-12-27
sujets: [poids]
---
# Gradient Episodic Memory

Gradient Episodic Memory for Continual Learning, 2017. [arXiv 1706.08840](https://arxiv.org/abs/1706.08840)

**Question :** Comment contraindre un nouveau gradient à partir de quelques exemples de problèmes déjà résolus ?

## Fonctionnement

Garder une petite mémoire épisodique par tâche. Calculer le gradient courant et ceux des anciens exemples. En cas d’interférence, projeter le gradient courant vers une direction compatible avec les contraintes de première approximation.

## Protocole

Évaluation sur des suites de tâches visuelles dont MNIST et CIFAR-100. Les auteurs formalisent la performance finale, le transfert vers le passé et le transfert vers de nouvelles tâches.

## Résultats des auteurs

Les expériences montrent comment limiter les interférences et parfois améliorer les tâches précédentes par apprentissage ultérieur.

## Limites

La contrainte est locale et dépend des exemples retenus. Le coût des gradients augmente avec le nombre de tâches.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Comparer tampon équilibré, échantillonnage uniforme et simple rejeu à mémoire égale. Mesurer oubli maximal par tâche, temps de mise à jour et transfert rétroactif.

## Liens

Logiciel : [[gradient-episodic-memory-logiciel]]

À comparer : [[elastic-weight-consolidation]], [[self-instruct]], [[clear]]
