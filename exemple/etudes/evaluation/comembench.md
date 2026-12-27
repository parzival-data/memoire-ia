---
type: etude
resume: "Évalue le partage utile et l’isolation des souvenirs dans différentes organisations d’équipe."
maj: 2026-12-27
sujets: [évaluation]
---
# CoMemBench

CoMemBench: Benchmarking Collaborative Memory Boundaries across Multi-Agent Workflow Topologies, 2026. [arXiv 2609.32192](https://arxiv.org/abs/2609.32192)

**Question :** Où les fuites apparaissent-elles quand un flux de travail se divise en plusieurs branches avant de fusionner ?

## Fonctionnement

Des graphes de dépendances définissent les tâches locales, les éléments qui doivent passer d’un nœud à un autre et les restrictions de circulation. Les artefacts produits sont évalués à plusieurs étapes.

## Protocole

Le banc comprend 800 flux composites sur quatre domaines, des passages d’artefacts vérifiables et des cas d’isolation appariés.

## Résultats des auteurs

Partager plus largement améliore la disponibilité des informations mais peut affaiblir leur isolation. Le classement change selon la structure des tâches et les violations prises en compte.

## Limites

Une moyenne globale peut cacher une défaillance systématique dans les branches parallèles ou lors d’une fusion.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Exécuter les mêmes sous-tâches en chaîne, en étoile puis avec branches convergentes. Relever pour chaque transition l’information nécessaire absente et l’information interdite transmise.

## Liens

À comparer : [[agentbench]], [[swe-bench]], [[locomo]]
