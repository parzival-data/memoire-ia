---
type: etude
resume: "Planifie des actions depuis des observations visuelles en simulant les transitions dans un espace latent."
maj: 2026-12-27
sujets: [monde]
---
# PlaNet

Learning Latent Dynamics for Planning from Pixels, 2018. [arXiv 1811.04551](https://arxiv.org/abs/1811.04551)

**Question :** Comment choisir des actions par projection à partir d’images lorsque les transitions sont incertaines ?

## Fonctionnement

Encoder les observations, estimer l’état latent et projeter des séquences d’actions candidates. Le planificateur concentre l’échantillonnage sur les meilleurs rendements prévus. Après une action, l’observation réelle permet de refaire le plan.

## Protocole

Tests de contrôle continu à partir d’images. L’étude analyse les prévisions à plusieurs étapes et compare les interactions requises à celles d’approches sans modèle.

## Résultats des auteurs

Les auteurs obtiennent une performance finale proche ou supérieure à plusieurs témoins avec moins d’épisodes dans les tâches retenues.

## Limites

La recherche répétée d’actions à chaque décision a un coût de latence. L’erreur de prédiction peut être faible sur les images et forte sur les récompenses.

## Pour un système d'agents

Séparer observations réelles, transitions prédites, politique d’action et signal de récompense.

Test possible : Faire varier la profondeur du plan et injecter une perturbation non prévue. Mesurer fréquence des révisions, délai de réaction et écart de rendement.

## Liens

À comparer : [[dreamer]], [[muzero]], [[dreamerv3]]
