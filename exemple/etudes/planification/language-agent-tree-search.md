---
type: etude
resume: "Intègre raisonnement, actions et observations à une recherche arborescente guidée par le modèle."
maj: 2026-12-27
sujets: [planification]
---
# Language Agent Tree Search

Language Agent Tree Search Unifies Reasoning Acting and Planning in Language Models, 2023. [arXiv 2310.04406](https://arxiv.org/abs/2310.04406)

**Question :** Comment réutiliser les observations et les échecs d’une branche pour orienter une autre tentative ?

## Fonctionnement

LATS sélectionne un nœud, développe des propositions d’action et évalue les états atteints. Des simulations et des réflexions sur les échecs orientent les nouvelles branches. Les valeurs sont propagées dans l’arbre.

## Protocole

Les auteurs évaluent notamment programmation sur HumanEval, recherche de réponses et décisions sur le Web avec plusieurs budgets d’exploration.

## Résultats des auteurs

Le papier rapporte 92,7 % de pass@1 sur HumanEval avec GPT-4 dans son protocole. Le résultat final suit une recherche interne à plusieurs étapes.

## Limites

Explorer plusieurs branches suppose de pouvoir simuler ou annuler une action. Cette hypothèse est fragile pour une opération externe irréversible.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Utiliser un environnement clonable. Mesurer le gain de la recherche par rapport à des essais indépendants, puis interdire le retour en arrière pour quantifier la dépendance au simulateur.

## Liens

À comparer : [[react]], [[graph-of-thoughts]], [[tree-of-thoughts]]
