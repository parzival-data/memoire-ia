---
type: etude
resume: "Combine révision guidée par des principes et apprentissage à partir de préférences produites par un modèle."
maj: 2026-12-27
sujets: [poids]
---
# Constitutional AI

Constitutional AI: Harmlessness from AI Feedback, 2022. [arXiv 2212.08073](https://arxiv.org/abs/2212.08073)

**Question :** Des principes explicites peuvent-ils encadrer à la fois la révision des exemples et les préférences utilisées pendant l’entraînement ?

## Fonctionnement

Une première phase produit critiques et réponses révisées puis entraîne le modèle sur ces exemples. Une seconde fait comparer des réponses selon les principes, apprend une préférence et utilise ce signal pour le renforcement.

## Protocole

L’évaluation examine les compromis entre utilité et réduction des comportements problématiques avec des jugements humains et des comparaisons de variantes.

## Résultats des auteurs

Les auteurs rapportent des améliorations de comportements visés par les principes et étudient le rôle du retour d’un modèle dans la formation des préférences.

## Limites

L’évaluateur peut partager les biais du générateur. Le choix et l’interprétation des principes participent au résultat.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Définir deux critères susceptibles d’entrer en tension et des cas témoins. Comparer révision ponctuelle, ajustement supervisé et variante renforcée avec évaluation humaine indépendante.

## Liens

À comparer : [[deep-reinforcement-learning-from-human-preferences]], [[deepseek-r1-et-r1-zero]], [[clear]]
