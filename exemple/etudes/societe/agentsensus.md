---
type: etude
resume: "Compresse les souvenirs communs de personnages en conservant des accès distincts à l’histoire."
maj: 2026-12-27
sujets: [société]
---
# Agentsensus

Agentsensus: Consensus-Compressed Shared Memory for Multi-Agent Story Worlds, 2026. [arXiv 2609.32297](https://arxiv.org/abs/2609.32297)

**Question :** Peut-on réduire le nombre de copies d’un événement partagé tout en conservant le point de vue de chaque personnage ?

## Fonctionnement

Le dispositif cherche le consensus sur les événements observés, relie les traces communes et permet à plusieurs personnages d’y accéder. La comparaison porte aussi sur la croissance du stockage au cours de l’histoire.

## Protocole

Des mondes narratifs sont simulés sur 40 à 80 tours face à trois mémoires individuelles avec granularité comparable. Une expérience fait varier l’horizon dans un même monde.

## Résultats des auteurs

Les auteurs rapportent 22 à 44 % d’entrées en moins que la référence la plus proche et une qualité jugée comparable ou supérieure selon les scénarios.

## Limites

Deux témoins d’une scène peuvent en tirer des conclusions opposées. Une représentation commune risque de gommer des divergences légitimes.

## Pour un système d'agents

Séparer l’état du monde, les observations privées et les échanges rendus publics.

Test possible : Donner des perceptions différentes d’un même événement à trois agents. Mesurer la compression, la conservation de chaque point de vue et la connaissance indue des détails privés.

## Liens

À comparer : [[generative-agents]], [[project-sid]], [[oasis]]
