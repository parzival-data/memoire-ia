---
type: etude
resume: "Étudie des modules de mémoire neuronale qui s’adaptent pendant le traitement d’une séquence."
maj: 2026-12-27
sujets: [neuronal]
---
# Titans

Titans: Learning to Memorize at Test Time, 2024. [arXiv 2501.00663](https://arxiv.org/abs/2501.00663)

**Question :** La surprise est-elle un signal utile pour modifier une mémoire neuronale pendant l’inférence ?

## Fonctionnement

La mémoire associative apprend des correspondances clés-valeurs en cours de lecture. La surprise est liée au gradient de la perte de mémorisation, avec mécanismes d’élan et de décroissance. Plusieurs variantes combinent ce module et l’attention locale.

## Protocole

Les auteurs évaluent modélisation de langue, raisonnement et rappel d’éléments dissimulés dans des séquences de grande taille.

## Résultats des auteurs

Le papier rapporte des expériences au-delà de deux millions de positions sur des tests de recherche ciblée. Cette longueur concerne le dispositif expérimental décrit.

## Limites

L’apprentissage à l’inférence du module interne se distingue d’un journal persistant explicite. Une surprise forte peut être du bruit.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Modifier la proportion de distracteurs surprenants dans un même flux. Comparer mémoire figée, mise à jour adaptative et réinitialisation pour quantifier le coût des faux événements saillants.

## Liens

À comparer : [[transformer-xl]], [[memoryllm]], [[neural-turing-machines]]
