---
type: etude
resume: "Fait produire et sélectionner des modifications de programmes sur des problèmes à score automatisable."
maj: 2026-12-27
sujets: [évolution]
---
# AlphaEvolve

AlphaEvolve: A coding agent for scientific and algorithmic discovery, 2025. [arXiv 2506.13131](https://arxiv.org/abs/2506.13131)

**Question :** Comment organiser une recherche de programmes lorsque de nombreux candidats peuvent être évalués automatiquement ?

## Fonctionnement

Une base conserve des programmes et leurs scores. Des modèles proposent des changements ciblés à partir de solutions parentes. Des évaluateurs filtrent les programmes, calculent les objectifs et réinjectent les candidats intéressants dans la population.

## Protocole

Études de cas sur optimisation de calcul, planification de ressources et recherche de procédures mathématiques dont la correction peut être vérifiée.

## Résultats des auteurs

L’équipe décrit des améliorations de composants existants ainsi que des procédures trouvées par exploration. Le travail de recherche et les réimplémentations publiques ont des périmètres différents.

## Limites

Sans oracle fiable, l’évolution peut exploiter un défaut du score. Les coûts d’une recherche étendue restent importants.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Choisir un algorithme simple dont on connaît l’optimum. Geler les tests, varier la diversité des parents et mesurer coût de découverte et validité sur des données cachées.

## Liens

À comparer : [[darwin-godel-machine]], [[gepa]], [[aflow]]
