---
type: etude
resume: "Mesure l’exécution de tâches ouvertes à travers un bureau, des fichiers et plusieurs applications."
maj: 2026-12-27
sujets: [évaluation]
---
# OSWorld

OSWorld: Benchmarking Multimodal Agents for Open-Ended Tasks in Real Computer Environments, 2024. [arXiv 2404.07972](https://arxiv.org/abs/2404.07972)

**Question :** Quelle part des échecs d’un agent de bureau provient de la perception des contrôles et de la connaissance des logiciels ?

## Fonctionnement

Les scénarios initialisent un système réel dans un environnement contrôlé. L’agent perçoit l’interface et envoie des actions. Des scripts propres aux tâches évaluent les fichiers, réglages ou résultats obtenus au lieu de demander une seule suite de clics.

## Protocole

Le banc initial comprend 369 tâches sur applications web et de bureau. Les auteurs comparent des participants humains et plusieurs agents multimodaux.

## Résultats des auteurs

Dans l’étude initiale, les humains réussissent plus de 72,36 % des tâches contre 12,24 % pour le meilleur agent évalué. Localisation des contrôles et connaissance pratique sont des difficultés fréquentes.

## Limites

Une mise à l’échelle de l’écran ou un changement d’application modifie les entrées. Ces taux ne représentent pas les systèmes actuels.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Figer les images système et tester deux résolutions. Enregistrer l’intention de chaque action et son effet réel pour distinguer erreur de localisation et mauvaise procédure.

## Liens

Logiciel : [[osworld-logiciel]]

À comparer : [[android-in-the-wild]], [[webarena]], [[agentbench]]
