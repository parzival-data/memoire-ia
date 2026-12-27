---
type: etude
resume: "Étudie le routage d’une requête entre plusieurs modèles selon la qualité attendue et le coût."
maj: 2026-12-27
sujets: [équipe]
---
# FrugalGPT

FrugalGPT: How to Use Large Language Models While Reducing Cost and Improving Performance, 2023. [arXiv 2305.05176](https://arxiv.org/abs/2305.05176)

**Question :** Quand une cascade de modèles peut-elle conserver la qualité tout en diminuant la dépense totale ?

## Fonctionnement

Construire une cascade de modèles et une politique de décision. Une étape accepte la réponse estimée satisfaisante ou appelle une autre ressource. La combinaison est réglée selon les performances et les coûts observés sur un jeu de requêtes.

## Protocole

Les auteurs comparent plusieurs stratégies de réduction des dépenses et des cascades apprises à l’emploi systématique du modèle le plus performant de la comparaison.

## Résultats des auteurs

Le texte rapporte jusqu’à 98 % de réduction des frais à performance comparable dans certaines conditions historiques. Les prix de l’étude ne sont pas un devis actuel.

## Limites

Les économies dépendent du mélange de requêtes, des fournisseurs et de la fiabilité du score d’acceptation.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Recalculer le coût local en temps, mémoire et énergie. Comparer petite instance, grande instance et cascade sur le même lot, en séparant échecs acceptés et escalades inutiles.

## Liens

À comparer : [[multi-agent-debate-mad]], [[autoagents]], [[metagpt]]
