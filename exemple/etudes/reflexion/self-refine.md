---
type: etude
resume: "Étudie une boucle où un modèle critique puis améliore ses propres réponses."
maj: 2026-12-27
sujets: [réflexion]
---
# Self-Refine

Self-Refine: Iterative Refinement with Self-Feedback, 2023. [arXiv 2303.17651](https://arxiv.org/abs/2303.17651)

**Question :** À modèle constant, une critique suivie d’une révision apporte-t-elle un gain face à la première réponse ?

## Fonctionnement

Générer une réponse initiale, demander un retour spécifique et utiliser ensemble problème, réponse et critique pour rédiger une révision. Répéter jusqu’au critère d’arrêt. Les poids du modèle restent fixes.

## Protocole

L’étude compare la boucle à une génération en une étape sur sept tâches. Les auteurs utilisent préférences humaines et métriques adaptées aux tâches.

## Résultats des auteurs

Les auteurs rapportent environ 20 points absolus de gain moyen sur leurs mesures. Ce chiffre réunit des tâches et des modes de notation différents.

## Limites

Une autocritique peut renforcer une erreur lorsque le modèle manque de connaissances. Le procédé seul ne conserve rien après clôture du dialogue.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : Comparer plusieurs générations indépendantes, une révision libre et une révision fondée sur une critique précise. Conserver le meilleur état validé pour détecter les dégradations tardives.

## Liens

Logiciel : [[self-refine-logiciel]]

À comparer : [[critic]], [[reflexion-article]], [[chain-of-verification]]
