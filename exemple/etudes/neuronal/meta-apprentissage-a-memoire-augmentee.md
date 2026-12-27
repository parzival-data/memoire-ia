---
type: etude
resume: "Étudie l’apprentissage d’une nouvelle association à partir d’un exemple en écrivant dans une mémoire externe."
maj: 2026-12-27
sujets: [neuronal]
---
# Méta-apprentissage à mémoire augmentée

One-shot Learning with Memory-Augmented Neural Networks, 2016. [arXiv 1605.06065](https://arxiv.org/abs/1605.06065)

**Question :** Comment une règle apprise sur de nombreux épisodes permet-elle d’associer rapidement une étiquette à une catégorie inconnue ?

## Fonctionnement

Les épisodes présentent des entrées puis leurs étiquettes avec décalage. Le contrôleur apprend à relier les deux par une écriture et à rappeler la classe par contenu. Une politique favorise les emplacements récents ou peu utilisés.

## Protocole

Les expériences incluent reconnaissance d’alphabets Omniglot avec classes et étiquettes renouvelées et tâches de régression.

## Résultats des auteurs

Les auteurs montrent une adaptation rapide au sein d’un épisode et étudient les effets de la capacité de stockage et du choix d’adressage.

## Limites

Le modèle a été entraîné sur une distribution de tâches. Une association ponctuelle apprise dans l’épisode ne constitue pas un acquis permanent.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Permuter les étiquettes entre épisodes et comparer remise à zéro, mémoire conservée et capacité limitée. Mesurer l’interférence avec les classes du lot précédent.

## Liens

À comparer : [[neural-turing-machines]], [[titans]], [[reseaux-de-hopfield-modernes]]
