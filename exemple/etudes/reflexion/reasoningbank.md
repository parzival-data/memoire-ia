---
type: etude
resume: "Extrait des stratégies de résolution à partir de réussites et d’échecs évalués par l’agent."
maj: 2026-12-27
sujets: [réflexion]
---
# ReasoningBank

ReasoningBank: Scaling Agent Self-Evolving with Reasoning Memory, 2025. [arXiv 2509.25140](https://arxiv.org/abs/2509.25140)

**Question :** Un échec correctement interprété peut-il devenir une méthode utile dans une tâche différente ?

## Fonctionnement

L’agent récupère des enseignements proches, accomplit une tâche et juge son résultat. Un extracteur transforme la trajectoire en recommandations mémorisables. MaTTS multiplie ou raffine les essais pour fournir des expériences contrastées.

## Protocole

L’étude examine navigation et ingénierie logicielle. Elle compare la qualité des solutions et les étapes consommées, puis varie les ressources consacrées aux expériences.

## Résultats des auteurs

Les auteurs signalent jusqu’à 20 % de gain relatif d’efficacité sur leur mesure de réussite et jusqu’à 16 % d’étapes en moins selon la comparaison.

## Limites

L’auto-évaluation peut mémoriser une explication fausse. Les variantes qui génèrent davantage d’essais consomment des ressources supplémentaires.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : À coût total égal, comparer stockage des succès, stockage des succès et échecs et absence de mémoire. Vérifier par des tests externes les leçons consultées sur un nouveau dépôt.

## Liens

À comparer : [[expel]], [[self-refine]], [[chain-of-verification]]
