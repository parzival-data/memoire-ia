---
type: etude
resume: "Étudie une recette de renforcement à modèle du monde réutilisable sur plusieurs domaines."
maj: 2026-12-27
sujets: [monde]
---
# DreamerV3

Mastering Diverse Domains through World Models, 2023. [arXiv 2301.04104](https://arxiv.org/abs/2301.04104)

**Question :** Une même recette d’entraînement peut-elle convenir à de nombreux mondes sans réglage propre à chacun ?

## Fonctionnement

Le modèle apprend une représentation et des transitions depuis l’expérience. L’acteur et le critique exploitent des trajectoires imaginées. Des transformations de valeurs, une normalisation des rendements et un équilibrage des pertes stabilisent l’apprentissage.

## Protocole

Les auteurs appliquent une configuration commune à des familles de tâches de contrôle et d’exploration très différentes, dont la recherche de diamants dans Minecraft.

## Résultats des auteurs

L’étude rapporte une large couverture de domaines avec un réglage commun et une réussite dans des scénarios à récompenses rares.

## Limites

Une recette réutilisable ne signifie pas qu’un unique agent conserve toutes les tâches apprises successivement. Vérifier quels paramètres sont réinitialisés.

## Pour un système d'agents

Séparer observations réelles, transitions prédites, politique d’action et signal de récompense.

Test possible : Comparer une exécution indépendante par monde à une politique entraînée sur une succession de mondes. Mesurer transfert et oubli au retour au monde initial.

## Liens

À comparer : [[dreamer]], [[muzero]], [[planet]]
