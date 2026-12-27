---
type: etude
resume: "Étend la recherche associative en réintroduisant le contexte des passages dans le graphe."
maj: 2026-12-27
sujets: [graphe]
---
# HippoRAG 2

From RAG to Memory: Non-Parametric Continual Learning for Large Language Models, 2025. [arXiv 2502.14802](https://arxiv.org/abs/2502.14802)

**Question :** La réintroduction des passages originaux dans un graphe de faits améliore-t-elle les associations sans sacrifier les détails ?

## Fonctionnement

Associer des nœuds de passages aux concepts extraits. Relier la requête à des faits candidats, les filtrer par reconnaissance avec un modèle, puis propager les scores de pertinence pour classer les passages.

## Protocole

Comparaison de recherches factuelles, associatives et de compréhension globale sur plusieurs jeux de questions. Les ablations examinent le rôle des passages et du filtrage.

## Résultats des auteurs

Les auteurs rapportent un gain de 7 % sur les tâches associatives face à l’encodeur de référence dans leur protocole et de meilleures performances sur plusieurs autres axes.

## Limites

Le modèle de filtrage ajoute une dépense à chaque requête. Une connaissance absente du corpus reste inaccessible.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Réutiliser le même corpus que pour HippoRAG. Retirer successivement les nœuds de passages et le filtrage, puis mesurer rappel, fidélité des citations et temps par requête.

## Liens

Logiciel : [[hipporag-et-hipporag-2]]

À comparer : [[hipporag]], [[magma]], [[graphrag]]
