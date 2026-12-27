---
type: etude
resume: "Représente le raisonnement par des dépendances autorisant combinaison et amélioration de résultats intermédiaires."
maj: 2026-12-27
sujets: [planification]
---
# Graph of Thoughts

Graph of Thoughts: Solving Elaborate Problems with Large Language Models, 2023. [arXiv 2308.09687](https://arxiv.org/abs/2308.09687)

**Question :** Dans quelles tâches la combinaison de plusieurs branches de raisonnement apporte-t-elle un avantage par rapport à un arbre ?

## Fonctionnement

Chaque nœud contient une proposition intermédiaire. Les arcs représentent les dépendances. Les opérations produisent de nouvelles propositions, évaluent, sélectionnent ou fusionnent des réponses et permettent des cycles de révision.

## Protocole

Les auteurs comparent plusieurs organisations du raisonnement sur des tâches dont le tri et la combinaison de résultats partiels. Ils suivent qualité et coût.

## Résultats des auteurs

Sur le tri, le papier annonce une amélioration de 62 % de sa mesure de qualité face à Tree of Thoughts dans l’essai correspondant.

## Limites

La structure du graphe et les règles de fusion demandent une conception adaptée au problème. Une fusion peut dupliquer des erreurs communes.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Faire résoudre un problème décomposable par deux branches, puis introduire un élément partagé. Vérifier si la fusion le déduplique et conserve les preuves des deux côtés.

## Liens

Logiciel : [[graph-of-thoughts-logiciel]]

À comparer : [[tree-of-thoughts]], [[react]], [[language-agent-tree-search]]
