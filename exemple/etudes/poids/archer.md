---
type: etude
resume: "Entraîne un agent de dialogue à optimiser les résultats qui dépendent de plusieurs tours."
maj: 2026-12-27
sujets: [poids]
---
# ArCHer

ArCHer: Training Language Model Agents via Hierarchical Multi-Turn RL, 2024. [arXiv 2402.19446](https://arxiv.org/abs/2402.19446)

**Question :** Comment attribuer une récompense tardive aux décisions de dialogue et aux jetons qui les expriment ?

## Fonctionnement

Une composante critique estime la valeur de décisions au niveau des échanges. La politique de génération agit au niveau des jetons. L’apprentissage hiérarchique relie la valeur de l’action complète aux mises à jour du modèle de langue.

## Protocole

Les auteurs étudient des tâches interactives sur plusieurs tours et la quantité d’expériences nécessaire, avec des modèles allant jusqu’à sept milliards de paramètres.

## Résultats des auteurs

Le papier rapporte des gains importants d’efficacité en données dans certaines comparaisons, avec un facteur proche de 100 pour la mesure annoncée.

## Limites

L’efficacité en échantillons ne détermine pas le temps de calcul. Des valeurs apprises sur un domaine peuvent mal généraliser à une nouvelle politique d’outil.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Garder un simulateur identique et faire varier le délai de récompense. Comparer interactions nécessaires, durée d’entraînement, valeur prédite et réussite finale.

## Liens

À comparer : [[deep-reinforcement-learning-from-human-preferences]], [[proximal-policy-optimization]], [[playing-atari-with-deep-reinforcement-learning]]
