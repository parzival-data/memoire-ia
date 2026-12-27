---
type: etude
resume: "Explore un arbre de solutions partielles avec évaluation et retour en arrière."
maj: 2026-12-27
sujets: [planification]
---
# Tree of Thoughts

Tree of Thoughts: Deliberate Problem Solving with Large Language Models, 2023. [arXiv 2305.10601](https://arxiv.org/abs/2305.10601)

**Question :** Quelles solutions deviennent accessibles si le modèle conserve simultanément plusieurs pistes et peut revenir en arrière ?

## Fonctionnement

Définir l’unité de progression, générer des propositions et évaluer les états intermédiaires par score ou vote. Une recherche en largeur ou en profondeur choisit les branches à poursuivre et peut revenir sur une première décision.

## Protocole

Trois tâches illustrent la méthode, dont le jeu du 24, l’écriture créative et des mini-mots croisés. Les critères de validité dépendent du problème.

## Résultats des auteurs

Sur le jeu du 24 avec GPT-4, le papier annonce 74 % de succès contre 4 % pour la référence avec raisonnement linéaire.

## Limites

La recherche utilise davantage d’appels. Un mauvais évaluateur peut élaguer la seule branche correcte.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Fixer le nombre total de propositions. Comparer échantillonnage indépendant et recherche en arbre, puis mesurer la proportion de solutions réalisables éliminées trop tôt.

## Liens

Logiciel : [[tree-of-thoughts-logiciel]]

À comparer : [[react]], [[graph-of-thoughts]], [[language-agent-tree-search]]
