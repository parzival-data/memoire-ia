---
type: etude
resume: "Ajoute une recherche de voisins sur les représentations clés-valeurs rencontrées pendant la lecture."
maj: 2026-12-27
sujets: [neuronal]
---
# Memorizing Transformers

Memorizing Transformers, 2022. [arXiv 2203.08913](https://arxiv.org/abs/2203.08913)

**Question :** Un modèle peut-il appliquer immédiatement une définition nouvelle conservée dans un index de représentations internes ?

## Fonctionnement

À une couche du Transformer, des paires clés-valeurs passées alimentent une mémoire externe. La recherche approchée de voisins est non différentiable. Les représentations retrouvées contribuent au calcul d’attention avec le contexte local.

## Protocole

L’étude examine des séquences étendues, dont des textes de mathématiques et des programmes, et varie la capacité de la mémoire interrogée.

## Résultats des auteurs

Les auteurs observent des gains de modélisation et une utilisation de fonctions ou théorèmes introduits dans le flux de test.

## Limites

L’état est lié aux représentations d’un modèle précis. Changer les poids peut rendre l’ancien index incohérent.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Définir une fonction nouvelle très loin de son appel, puis introduire une autre définition locale. Mesurer le choix de version et le coût de recherche.

## Liens

À comparer : [[compressive-transformer]], [[transformer-xl]], [[memoryllm]]
