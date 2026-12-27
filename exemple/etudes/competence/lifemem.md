---
type: etude
resume: "Regroupe des trajectoires selon leur structure de travail pour en extraire des compétences."
maj: 2026-12-27
sujets: [compétence]
---
# LifeMem

LifeMem: Enabling Lifelong Experience Reuse for LLM Agents, 2026. [arXiv 2609.12655](https://arxiv.org/abs/2609.12655)

**Question :** Une ressemblance entre les étapes de travail aide-t-elle à transférer une compétence entre deux tâches formulées différemment ?

## Fonctionnement

Organiser les trajectoires selon les flux de travail sous-jacents, extraire des compétences et conserver des exemples d’exécution. À l’inférence, rechercher les deux niveaux pour guider les actions.

## Protocole

Les expériences couvrent dix environnements et plus de 13 000 tâches, avec environ 2 000 trajectoires annotées supplémentaires. L’analyse fait varier la présentation en flux.

## Résultats des auteurs

Le regroupement de trajectoires ayant une structure similaire favorise le réemploi. L’ordre de présentation des tâches a une incidence sur le résultat.

## Limites

Un flux regroupé par familles favorise artificiellement la réutilisation récente par rapport à un flux très entrelacé.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Tester les mêmes tâches en blocs, en ordre aléatoire et après une longue période sans tâche apparentée. Séparer taux de rappel et exécution correcte de la procédure.

## Liens

À comparer : [[voyager]], [[spem]], [[memcryst]]
