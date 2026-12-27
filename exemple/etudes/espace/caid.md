---
type: etude
resume: "Évalue la délégation centralisée de travaux asynchrones dans des répertoires isolés."
maj: 2026-12-27
sujets: [espace]
---
# CAID

Effective Strategies for Asynchronous Software Engineering Agents, 2026. [arXiv 2603.21489](https://arxiv.org/abs/2603.21489)

**Question :** Quelle part du travail logiciel peut avancer en parallèle si les dépendances et la fusion restent centralisées ?

## Fonctionnement

Un gestionnaire construit les sous-tâches et leur ordre partiel. Chaque participant travaille dans son propre répertoire Git et produit des commits. Les branches sont intégrées suivant les dépendances avant validation de l’ensemble.

## Protocole

Les expériences portent sur la reproduction d’articles avec PaperBench et le développement de bibliothèques Python avec Commit0, avec comparaison à des références mono-agent.

## Résultats des auteurs

Les auteurs annoncent des gains absolus de 25,6 et 14,7 points dans les deux cadres respectifs et identifient la stratégie de branchement et de fusion comme facteur important.

## Limites

Le gestionnaire doit pouvoir anticiper suffisamment les dépendances. Les bénéfices peuvent s’effacer si toutes les sous-tâches touchent la même interface.

## Pour un système d'agents

Distinguer coordination des intentions, édition concurrente et validation du résultat fusionné.

Test possible : Sur un même dépôt, faire varier le chevauchement des fichiers et des API. Comparer durée totale, temps d’attente, nombre de résolutions manuelles et tests cassés après fusion.

## Liens

À comparer : [[agyn]], [[parallact]], [[openhands-plateforme-experimentale]]
