---
type: etude
resume: "Combine des observations passées et des scènes visuelles prédites pour guider la navigation."
maj: 2026-12-27
sujets: [monde]
---
# Planning from Imagination

Planning from Imagination: Episodic Simulation and Episodic Memory for Vision-and-Language Navigation, 2024. [arXiv 2412.01857](https://arxiv.org/abs/2412.01857)

**Question :** Comment des scènes imaginées peuvent-elles guider la navigation là où aucune observation directe n’existe encore ?

## Fonctionnement

L’agent enrichit sa mémoire à partir des déplacements réels et de prédictions visuelles. Des tâches de préentraînement développent la production de vues futures. Ces représentations guident ensuite des décisions de navigation.

## Protocole

Les auteurs testent la navigation dans des environnements non vus et examinent le succès pondéré par la longueur du trajet, ou SPL.

## Résultats des auteurs

Ils rapportent des améliorations de SPL dans leur dispositif et présentent des exemples de scènes futures générées.

## Limites

Une vue réaliste peut être fausse. La mémoire doit garder la différence entre une scène prédite et une observation réelle.

## Pour un système d'agents

Séparer observations réelles, transitions prédites, politique d’action et signal de récompense.

Test possible : Introduire une porte fermée après une prédiction favorable. Mesurer le délai de correction, les détours et la fréquence à laquelle la prédiction est citée comme observation.

## Liens

À comparer : [[planet]], [[muzero]], [[dreamer]]
