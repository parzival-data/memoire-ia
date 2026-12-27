---
type: etude
resume: "Distingue les protocoles où l’identité de tâche est fournie, implicite ou à inférer avec la classe."
maj: 2026-12-27
sujets: [synthèse]
---
# Trois scénarios d’apprentissage continu

Three scenarios for continual learning, 2019. [arXiv 1904.07734](https://arxiv.org/abs/1904.07734)

**Question :** Que sait le modèle sur l’identité de la tâche au moment de la prédiction et comment cela affecte-t-il la comparaison ?

## Fonctionnement

Task-IL indique la tâche, Domain-IL conserve une sémantique de sortie commune malgré le changement de domaine, Class-IL exige de choisir parmi les classes déjà rencontrées sans connaître la tâche. Les auteurs reclassent les protocoles avec ces critères.

## Protocole

Plusieurs stratégies de régularisation et de rejeu sont testées sur des versions de MNIST découpées ou permutées dans les trois scénarios.

## Résultats des auteurs

Des méthodes compétitives avec l’identifiant de tâche perdent leur avantage quand celui-ci disparaît. Les résultats montrent l’importance de spécifier ce que voit le modèle au test.

## Limites

Ces petits jeux ne reproduisent pas les interactions ouvertes d’un assistant personnel.

## Pour un système d'agents

Choisir les axes de comparaison avant les outils.

Test possible : Exécuter un même test avec identifiant de projet, sans identifiant et avec des catégories nouvelles. Empêcher le routeur de consulter des métadonnées indisponibles en exploitation.

## Liens

À comparer : [[memory-in-the-age-of-ai-agents]], [[agentic-rag-revue-des-architectures]], [[multi-agent-memory-lecture-architecturale]]
