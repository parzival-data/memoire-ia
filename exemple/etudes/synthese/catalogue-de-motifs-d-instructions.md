---
type: etude
resume: "Décrit des formes d’instructions réutilisables pour piloter un modèle conversationnel."
maj: 2026-12-27
sujets: [synthèse]
---
# Catalogue de motifs d’instructions

A Prompt Pattern Catalog to Enhance Prompt Engineering with ChatGPT, 2023. [arXiv 2302.11382](https://arxiv.org/abs/2302.11382)

**Question :** Comment décrire une instruction de façon suffisamment abstraite pour la transférer d’un domaine à l’autre ?

## Fonctionnement

Chaque motif explicite une intention, un contexte d’utilisation, des éléments indispensables, un exemple et des conséquences. Plusieurs motifs peuvent être combinés pour déterminer le rôle, la forme de la sortie et les vérifications demandées.

## Protocole

Le texte s’appuie sur des exemples de conversations avec ChatGPT, notamment pour le développement logiciel, et propose une structure de documentation commune.

## Résultats des auteurs

La contribution est un vocabulaire de conception et de réutilisation des instructions. Les exemples illustrent des comportements possibles.

## Limites

Les réponses sont sensibles au modèle et à sa version. Un exemple n’établit pas une probabilité de réussite reproductible.

## Pour un système d'agents

Choisir les axes de comparaison avant les outils.

Test possible : Versionner un motif comme une fonction avec paramètres et sorties attendues. Comparer plusieurs formulations et plusieurs modèles sur un lot fixe de cas limites.

## Liens

À comparer : [[panorama-des-agents-autonomes-a-modeles-de-langue]], [[panorama-du-rag-pour-modeles-de-langue]], [[quarante-ans-d-architectures-cognitives]]
