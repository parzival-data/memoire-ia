---
type: etude
resume: "Explique comment un graphe temporel issu de conversations peut servir de mémoire entre sessions."
maj: 2026-12-27
sujets: [graphe]
---
# Zep

Zep: A Temporal Knowledge Graph Architecture for Agent Memory, 2025. [arXiv 2501.13956](https://arxiv.org/abs/2501.13956)

**Question :** Comment distinguer un fait valable hier d’une correction reçue aujourd’hui avec effet rétroactif ?

## Fonctionnement

Les épisodes fournissent des entités et des relations. La résolution d’identité rapproche les mentions. Les relations ont une période de validité et des traces d’ingestion. Des recherches textuelles, vectorielles et par voisinage alimentent le contexte de réponse.

## Protocole

Comparaison sur Deep Memory Retrieval puis LongMemEval, qui introduit des conversations longues, des mises à jour et de la synthèse entre sessions.

## Résultats des auteurs

Sur Deep Memory Retrieval, les auteurs donnent 94,8 % contre 93,4 % pour la référence. Les expériences longues mettent davantage en évidence les différences de coût et de rappel.

## Limites

Une entité mal fusionnée ou une date implicite fausse la chronologie. Ces scores du système complet ne s’attribuent pas au seul moteur Graphiti.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Injecter un changement de poste annoncé tardivement. Interroger la situation à deux dates et la connaissance disponible à ces mêmes dates, en vérifiant les épisodes qui justifient chaque réponse.

## Liens

Logiciel : [[zep-logiciel]]

À comparer : [[graphrag]], [[arigraph]], [[hipporag-2]]
