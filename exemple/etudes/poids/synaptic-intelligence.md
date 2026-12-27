---
type: etude
resume: "Estime l’importance d’un paramètre pendant l’entraînement pour protéger les acquis."
maj: 2026-12-27
sujets: [poids]
---
# Synaptic Intelligence

Continual Learning Through Synaptic Intelligence, 2017. [arXiv 1703.04200](https://arxiv.org/abs/1703.04200)

**Question :** Les changements réellement utiles pendant l’optimisation permettent-ils de déterminer les poids à protéger ensuite ?

## Fonctionnement

Pendant une tâche, accumuler les contributions des déplacements des poids le long de la trajectoire d’optimisation. Les normaliser par leur déplacement net stabilisé. Utiliser ces importances dans une pénalité lors des tâches suivantes.

## Protocole

Étude de suites de problèmes de classification, dont les variantes de MNIST, avec comparaison à l’entraînement séquentiel sans protection et à d’autres régularisations.

## Résultats des auteurs

Les auteurs observent un meilleur maintien des performances antérieures et montrent comment collecter l’importance pendant l’optimisation.

## Limites

L’estimation dépend de la trajectoire du solveur et du découpage des tâches. Une capacité protégée excessivement peut freiner la suite.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Opposer cette règle à EWC sur la même séquence et les mêmes initialisations. Mesurer temps supplémentaire, mémoire, précision finale et coût d’apprentissage de la dernière tâche.

## Liens

À comparer : [[elastic-weight-consolidation]], [[clear]], [[self-instruct]]
