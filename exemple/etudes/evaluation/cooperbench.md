---
type: etude
resume: "Mesure le coût de coordination de deux développeurs artificiels travaillant sur le même dépôt."
maj: 2026-12-27
sujets: [évaluation]
---
# CooperBench

CooperBench: Why Coding Agents Cannot be Your Teammates Yet, 2026. [arXiv 2601.13295](https://arxiv.org/abs/2601.13295)

**Question :** Une paire d’agents développe-t-elle deux fonctionnalités plus sûrement qu’un seul agent responsable des deux ?

## Fonctionnement

Chaque participant reçoit une évolution différente d’une même base de code. Les modifications peuvent entrer en conflit. Des tests écrits par des spécialistes évaluent si les fonctionnalités coexistent après intégration.

## Protocole

Plus de 600 tâches couvrent 12 bibliothèques et quatre langages. La réalisation en binôme est comparée à celle des deux changements par un seul agent.

## Résultats des auteurs

Les auteurs observent en moyenne un taux de réussite inférieur de 30 % pour les binômes dans leur évaluation, malgré l’émergence de négociations et de divisions du travail.

## Limites

La topologie des dépendances et les outils de communication modifient l’avantage du parallélisme. Ce résultat ne vaut pas pour toute équipe.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Évaluer chaque correctif isolément puis ensemble. Consigner les tests qui passent séparément et échouent à la fusion, avec la première annonce de dépendance et le temps de réparation.

## Liens

À comparer : [[swe-bench]], [[osworld]], [[android-in-the-wild]]
