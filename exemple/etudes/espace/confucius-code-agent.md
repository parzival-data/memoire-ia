---
type: etude
resume: "Combine orchestration, notes persistantes et extensions pour travailler sur de grands dépôts."
maj: 2026-12-27
sujets: [espace]
---
# Confucius Code Agent

Confucius Code Agent: Scalable Agent Scaffolding for Real-World Codebases, 2025. [arXiv 2512.10398](https://arxiv.org/abs/2512.10398)

**Question :** Comment coordonner les changements de contexte, les notes et les outils d’un agent chargé d’un dépôt volumineux ?

## Fonctionnement

Un orchestrateur gère le contexte long, des notes conservent les connaissances du projet et des extensions exposent les outils. Un méta-agent facilite la construction et l’évaluation de variantes de l’agent.

## Protocole

L’évaluation sur SWE-Bench-Pro compare des configurations de recherche et commerciales en contrôlant dépôts, modèles de base et accès aux outils selon les auteurs.

## Résultats des auteurs

Le système atteint 59 % de Resolve@1 dans la configuration publiée. Cette valeur ne se compare pas directement à un taux sur une autre version de SWE-bench.

## Limites

La persistance crée un risque de contamination si des notes issues d’une tâche de test restent disponibles pour une tâche voisine.

## Pour un système d'agents

Distinguer coordination des intentions, édition concurrente et validation du résultat fusionné.

Test possible : Vider les notes entre projets et séparer les tickets par date. Comparer sessions neuves, notes de projet antérieures autorisées et notes provenant de tickets indépendants.

## Liens

À comparer : [[openhands-plateforme-experimentale]], [[agyn]], [[caid]]
