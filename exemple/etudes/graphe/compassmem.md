---
type: etude
resume: "Segmente un flux d’interactions en événements reliés par des dépendances logiques."
maj: 2026-12-27
sujets: [graphe]
---
# CompassMem

Memory Matters More: Event-Centric Memory as a Logic Map for Agent Searching and Reasoning, 2026. [arXiv 2601.04726](https://arxiv.org/abs/2601.04726)

**Question :** La détection des frontières entre événements permet-elle de mieux retrouver les dépendances d’un récit long ?

## Fonctionnement

Détecter progressivement les limites d’événements. Extraire des relations logiques pour construire un graphe. Lors d’une requête, exploiter la structure pour explorer des preuves qui se complètent au lieu de se limiter aux passages similaires.

## Protocole

Les expériences comparent qualité de recherche et raisonnement sur des historiques longs, notamment dans NarrativeQA, avec plusieurs modèles de base.

## Résultats des auteurs

Les auteurs observent des gains sur la récupération et sur les réponses produites. L’architecture donne une représentation explicite des dépendances entre événements.

## Limites

La segmentation et l’interprétation des liens sont deux sources d’erreur distinctes. Un événement divisé à tort peut disparaître du parcours.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Construire un récit avec une même action à deux dates. Comparer découpe fixe, segmentation seule et graphe complet en vérifiant les chemins utilisés.

## Liens

À comparer : [[hipporag-2]], [[zep]], [[magma]]
