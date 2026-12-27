---
type: etude
resume: "Étudie l’effet de la position d’une preuve dans un contexte long."
maj: 2026-12-27
sujets: [évaluation]
---
# Lost in the Middle

Lost in the Middle: How Language Models Use Long Contexts, 2023. [arXiv 2307.03172](https://arxiv.org/abs/2307.03172)

**Question :** La réponse change-t-elle si le même passage justificatif se trouve au début, au milieu ou à la fin du contexte ?

## Fonctionnement

Placer un passage pertinent ou une paire clé-valeur à différentes positions dans un ensemble de distracteurs. Maintenir la question et l’information attendue constantes. Comparer les prédictions selon la longueur et la position.

## Protocole

Les auteurs emploient des questions sur plusieurs documents et une tâche contrôlée de rappel de valeurs. Ils testent plusieurs modèles et longueurs de contexte.

## Résultats des auteurs

Les résultats font souvent apparaître un avantage pour le début ou la fin du contexte et une baisse au milieu, y compris pour des modèles prévus pour de longues entrées.

## Limites

L’effet varie avec le modèle, la formulation et le nombre de distracteurs. Il ne faut pas supposer une courbe universelle.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Conserver les mêmes passages, permuter l’emplacement de la preuve et mesurer l’écart maximal d’exactitude. Répéter après reclassement et compression.

## Liens

À comparer : [[swe-bench]], [[locomo]], [[longmemeval]]
