---
type: etude
resume: "Utilise un graphe de dépendances pour coordonner l’équipe et apprendre des procédures collectives."
maj: 2026-12-27
sujets: [compétence]
---
# SEPM

SEPM: Self-Evolving Procedural Memory Grounded in Task Graphs for Multi-Agent Collaboration, 2026. [arXiv 2610.14515](https://arxiv.org/abs/2610.14515)

**Question :** Comment transformer un plan exécuté par plusieurs agents en une procédure transférable à une autre équipe ?

## Fonctionnement

Pendant l’exécution, un tableau commun suit l’état des tâches et aide à détecter les désaccords sur le but, le plan ou le monde. Après validation, actions et dépendances alimentent une procédure réutilisable. Les erreurs récurrentes deviennent des contraintes.

## Protocole

Comparaison sur trois tâches avec AutoGen et DyLAN, soit six configurations. Les auteurs évaluent séparément état partagé, représentation et évolution procédurale.

## Résultats des auteurs

Le score moyen passe de 37,94 à 60,84 % avec AutoGen et de 33,99 à 48,60 % avec DyLAN dans les expériences rapportées.

## Limites

Le gain agrégé mêle coordination immédiate et mémoire entre épisodes. Il dépend des signaux disponibles pour valider l’action.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Croiser tableau actif ou inactif et procédure rappelée ou absente. Modifier une dépendance au deuxième essai et mesurer les plans invalides effectivement bloqués.

## Liens

À comparer : [[voyager]], [[spem]], [[g-memory]]
