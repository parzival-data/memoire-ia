---
type: etude
resume: "Présente un environnement programmable où plusieurs types d’agents logiciels peuvent employer des outils communs."
maj: 2026-12-27
sujets: [espace]
---
# OpenHands, plateforme expérimentale

OpenHands: An Open Platform for AI Software Developers as Generalist Agents, 2024. [arXiv 2407.16741](https://arxiv.org/abs/2407.16741)

**Question :** Peut-on comparer les stratégies de développement et de navigation dans une même infrastructure d’exécution ?

## Fonctionnement

Un agent dialogue avec un environnement d’exécution qui expose commandes, fichiers et navigation. La plateforme permet de définir de nouveaux agents, de composer leurs actions et de brancher des évaluateurs adaptés aux tâches.

## Protocole

Les auteurs rapportent une étude portant sur quinze tâches d’évaluation incluant SWE-bench et WebArena. La publication documente l’ancien nom OpenDevin.

## Résultats des auteurs

La contribution fournit une infrastructure commune et des résultats sur des domaines logiciels et web. La plateforme permet d’examiner les trajectoires complètes.

## Limites

Les interfaces et les agents fournis aujourd’hui ont pu changer. Un score dépend de la configuration du modèle et du temps de travail disponible.

## Pour un système d'agents

Distinguer coordination des intentions, édition concurrente et validation du résultat fusionné.

Test possible : Fixer image de l’environnement, dépendances, modèle et budget. Rejouer les échecs depuis le dernier état valide pour séparer défaillance de l’outil et erreur de décision.

## Liens

Logiciel : [[openhands-anciennement-opendevin]]

À comparer : [[confucius-code-agent]], [[agyn]], [[parallact]]
