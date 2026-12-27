---
type: etude
resume: "Couple un contrôleur neuronal à une matrice de mémoire lisible et modifiable."
maj: 2026-12-27
sujets: [neuronal]
---
# Neural Turing Machines

Neural Turing Machines, 2014. [arXiv 1410.5401](https://arxiv.org/abs/1410.5401)

**Question :** Un contrôleur neuronal peut-il apprendre à adresser une matrice pour reproduire des opérations algorithmiques ?

## Fonctionnement

Les têtes produisent des poids d’attention sur les emplacements. L’adressage combine similarité de contenu, interpolation et déplacement. Les opérations d’effacement et d’ajout transforment la matrice. L’ensemble est entraîné par gradient.

## Protocole

Les expériences incluent copie, copie répétée, rappel associatif et tri par priorité. La généralisation est examinée sur des séquences différentes de celles de l’entraînement.

## Résultats des auteurs

Le système apprend des comportements proches de procédures simples à partir d’exemples d’entrée et de sortie.

## Limites

La mémoire de calcul de l’épisode est généralement réinitialisée. Le succès sur une longueur donnée ne garantit pas la généralisation algorithmique.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Entraîner sur des séquences courtes et multiplier la longueur au test. Visualiser les positions lues et écrites lors de la première erreur.

## Liens

À comparer : [[titans]], [[meta-apprentissage-a-memoire-augmentee]], [[reseaux-de-hopfield-modernes]]
