---
type: etude
resume: "Unifie plusieurs architectures neuronales qui calculent sur des entités et leurs relations."
maj: 2026-12-27
sujets: [graphe]
---
# Biais relationnels et réseaux de graphes

Relational inductive biases, deep learning, and graph networks, 2018. [arXiv 1806.01261](https://arxiv.org/abs/1806.01261)

**Question :** Comment organiser le calcul neuronal pour représenter séparément les objets, leurs relations et le contexte d’ensemble ?

## Fonctionnement

Le bloc de réseau de graphes met à jour attributs d’arêtes, propriétés des nœuds et état global. Des opérations d’agrégation transmettent l’information entre ces niveaux indépendamment de l’ordre d’énumération des objets.

## Protocole

La publication rassemble des travaux et montre comment plusieurs modèles se reformulent à l’aide d’une famille d’opérateurs communs.

## Résultats des auteurs

Les auteurs proposent une grammaire de conception qui relie apprentissage profond et raisonnement sur des ensembles d’objets en interaction.

## Limites

Un réseau de graphes est une procédure de calcul apprise. La véracité des relations qui lui sont fournies relève d’une autre validation.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Comparer des graphes de même contenu avec ordre des nœuds permuté puis avec un nombre inédit d’objets. Séparer invariance au renommage et généralisation structurelle.

## Liens

À comparer : [[arigraph]], [[grag]], [[magma]]
