---
type: etude
resume: "Regroupe les témoignages apparentés pour arbitrer des souvenirs contradictoires."
maj: 2026-12-27
sujets: [collectif]
---
# Beyond Memory Majority

Beyond Memory Majority: Latent-Source Reasoning for Multi-Agent Memory Arbitration, 2026. [arXiv 2608.19701](https://arxiv.org/abs/2608.19701)

Mécanisme contrôlé sur le résumé arXiv le 27/12/2026.

**Question :** Comment détecter que cinq souvenirs concordants proviennent en réalité d’une seule observation ?

## Fonctionnement

Pour chaque requête, le système regroupe les éléments de preuve par dépendance probable. Il combine une estimation neuronale des dépendances avec les indications de provenance, puis arbitre les versions concurrentes selon ces groupes.

## Protocole

Les expériences construisent des cas où des souvenirs corrélés peuvent former une majorité trompeuse et comparent les décisions aux règles concurrentes.

## Résultats des auteurs

Les auteurs décrivent une meilleure résistance aux fausses majorités sur les cas évalués.

## Limites

Le modèle peut regrouper des observations réellement indépendantes qui emploient des mots proches. Une provenance manquante rend l’arbitrage incertain.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Présenter une observation exacte et cinq reformulations d’une même erreur. Faire varier la visibilité des sources puis remplacer les copies par cinq témoins indépendants.

## Liens

À comparer : [[g-memory]], [[aim]], [[statefuse]]
