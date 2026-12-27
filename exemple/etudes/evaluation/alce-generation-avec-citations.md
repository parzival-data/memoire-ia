---
type: etude
resume: "Évalue conjointement exactitude du texte, couverture des citations et qualité des preuves."
maj: 2026-12-27
sujets: [évaluation]
---
# ALCE, génération avec citations

Enabling Large Language Models to Generate Text with Citations, 2023. [arXiv 2305.14627](https://arxiv.org/abs/2305.14627)

**Question :** Une réponse accompagnée de citations dispose-t-elle réellement de preuves pour toutes ses affirmations ?

## Fonctionnement

Fournir au générateur un ensemble de documents, demander des références associées aux affirmations et vérifier les relations de soutien. La couverture des affirmations et l’utilité de chaque citation sont examinées séparément.

## Protocole

Les expériences utilisent notamment ASQA, QAMPARI et ELI5, avec différents modèles de recherche et de génération ainsi que des contrôles humains.

## Résultats des auteurs

Sur ELI5, même les meilleurs systèmes étudiés manquent d’un appui complet dans environ la moitié des cas signalés par les auteurs.

## Limites

Un vérificateur automatique peut manquer une nuance ou une justification qui nécessite de réunir plusieurs passages. Les documents eux-mêmes peuvent être faux.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Découper chaque réponse en affirmations vérifiables. Faire annoter indépendamment support complet, partiel ou absent et comparer cette annotation aux scores de citation automatiques.

## Liens

À comparer : [[locomo]], [[arc-ai2-reasoning-challenge]], [[swe-bench]]
