---
type: etude
resume: "Fait évoluer des traces neuronales par activation, association et oubli."
maj: 2026-12-27
sujets: [oubli]
---
# Memoria

Memoria: Resolving Fateful Forgetting Problem through Human-Inspired Memory Architecture, 2023. [arXiv 2310.03052](https://arxiv.org/abs/2310.03052)

**Question :** Une organisation évolutive des traces neuronales peut-elle conserver des dépendances éloignées et produire des profils de rappel observables ?

## Fonctionnement

Des représentations temporaires sont converties en engrammes. La coactivation renforce des associations et la récupération peut prolonger la durée de vie des traces. Les traces qui ne sont plus entretenues finissent par sortir de la mémoire.

## Protocole

Tests sur tri, modélisation de langue et classification. L’analyse étudie les profils de rappel en fonction de la position et de la proximité temporelle.

## Résultats des auteurs

Les auteurs observent des effets de primauté, de récence et de contiguïté temporelle ainsi que des gains sur les tâches étudiées.

## Limites

La ressemblance d’un profil de rappel avec celui d’humains ne valide pas les mécanismes biologiques. Une intégration neuronale exige plus qu’une base documentaire.

## Pour un système d'agents

Spécifier séparément la baisse de priorité, l’invalidation, la compression et la suppression.

Test possible : Tracer le taux de rappel par position pour plusieurs durées de vie puis supprimer le renforcement des liens. Mesurer aussi la mémoire vive consommée.

## Liens

À comparer : [[memorybank]], [[do-agents-need-to-sleep]], [[sleep-consolidated-memory]]
