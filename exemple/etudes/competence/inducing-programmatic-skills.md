---
type: etude
resume: "Transforme des suites d’actions en fonctions vérifiables et réutilisables."
maj: 2026-12-27
sujets: [compétence]
---
# Inducing Programmatic Skills

Inducing Programmatic Skills for Agentic Tasks, 2025. [arXiv 2504.06821](https://arxiv.org/abs/2504.06821)

Mécanisme contrôlé sur le résumé arXiv le 27/12/2026.

**Question :** Dans quelles conditions une compétence programmée dépasse-t-elle une consigne textuelle décrivant les mêmes actions ?

## Fonctionnement

La méthode ASI induit des programmes à partir d’actions élémentaires puis les vérifie avant intégration. Des opérations comme plusieurs clics sont réunies en une compétence plus générale que l’agent peut rappeler et adapter.

## Protocole

Comparaison à un agent statique et à des compétences textuelles sur navigation web, puis étude du réemploi quand le site change.

## Résultats des auteurs

Les auteurs rapportent des améliorations de réussite de 23,5 % et 11,3 % face aux deux témoins et une réduction de 10,7 à 15,3 % du nombre d’étapes.

## Limites

Un test réussi sur un site donné ne garantit pas la conservation des effets sur une nouvelle version. L’évaluation doit aussi compter les erreurs silencieuses.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Changer une étiquette puis une condition métier sans changer le bouton. Exiger une vérification des effets avant la réutilisation et séparer adaptation syntaxique et correction fonctionnelle.

## Liens

À comparer : [[voyager]], [[language-models-as-tool-makers]], [[spem]]
