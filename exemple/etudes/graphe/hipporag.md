---
type: etude
resume: "Explore la récupération associative de plusieurs passages en une recherche sur graphe."
maj: 2026-12-27
sujets: [graphe]
---
# HippoRAG

HippoRAG: Neurobiologically Inspired Long-Term Memory for Large Language Models, 2024. [arXiv 2405.14831](https://arxiv.org/abs/2405.14831)

**Question :** Comment retrouver un passage indispensable lorsqu’il ne ressemble pas à la question mais partage une entité avec un autre passage ?

## Fonctionnement

Une extraction de triplets construit un graphe de phrases nominales. Les formulations proches sont reliées. Les entités de la question amorcent un PageRank personnalisé. Les scores des nœuds servent à classer les passages sources.

## Protocole

Évaluation de la recherche multi-saut notamment sur MuSiQue et 2WikiMultiHopQA, avec comparaison aux recherches denses et aux stratégies itératives.

## Résultats des auteurs

Le papier rapporte des gains de rappel et une baisse du coût de requête par rapport à certaines méthodes itératives. La construction de l’index est un coût distinct.

## Limites

Une relation manquante bloque la propagation. Un concept ambigu peut attirer des passages hors sujet.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Masquer un lien intermédiaire puis ajouter un homonyme. Examiner la présence des deux preuves dans les cinq premiers passages et le coût complet, ingestion comprise.

## Liens

Logiciel : [[hipporag-et-hipporag-2]]

À comparer : [[hipporag-2]], [[graphrag]], [[arigraph]]
