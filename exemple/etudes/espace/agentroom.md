---
type: etude
resume: "Étudie l’édition simultanée d’un projet avec fusion de données et coordination explicite entre agents."
maj: 2026-12-27
sujets: [espace]
---
# AgentRoom

AgentRoom: Concurrent Multi-Agent Coding in a CRDT-Backed Shared Workspace, 2026. [arXiv 2608.23740](https://arxiv.org/abs/2608.23740)

**Question :** Quand des agents modifient simultanément un dépôt, que gagne-t-on à coordonner les intentions en plus de fusionner le texte ?

## Fonctionnement

Le système partage un espace de fichiers synchronisé par CRDT. Des outils MCP permettent de réserver un fichier, signaler un état et diffuser un message. La coordination rend visibles les intentions avant la fusion.

## Protocole

Cinq agents de programmation en ligne de commande sont étudiés avec variantes de coordination, travail séquentiel et fusion parallèle. Les auteurs distinguent notes du juge et retrait de composants.

## Résultats des auteurs

Le contraste moyen du juge favorise le système complet face à la fusion parallèle. Les variantes donnent un ordre de performance, sans isoler un pourcentage causal pour chaque mécanisme.

## Limites

La préférence d’un juge automatique ne suffit pas à établir l’absence de bugs. Une fusion textuelle valide peut casser un contrat d’API.

## Pour un système d'agents

Distinguer coordination des intentions, édition concurrente et validation du résultat fusionné.

Test possible : Faire changer simultanément la signature d’une fonction et son appelant. Comparer CRDT seul, annonces et réservations sur tests d’intégration, attentes et conflits logiques.

## Liens

À comparer : [[openhands-plateforme-experimentale]], [[parallact]], [[caid]]
