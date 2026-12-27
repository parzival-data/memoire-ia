---
type: etude
resume: "Entraîne deux agents à gérer et consulter une mémoire externe."
maj: 2026-12-27
sujets: [poids]
---
# Memory-R1

Memory-R1: Enhancing Large Language Model Agents to Manage and Utilize Memories via Reinforcement Learning, 2025. [arXiv 2508.19828](https://arxiv.org/abs/2508.19828)

**Question :** Peut-on apprendre à ajouter, modifier ou supprimer un souvenir à partir de la seule qualité des réponses finales ?

## Fonctionnement

Un gestionnaire apprend à ajouter, modifier, supprimer ou laisser inchangée une entrée. Un second agent présélectionne des souvenirs et raisonne dessus. Les auteurs ajustent les deux politiques par renforcement, notamment avec PPO et GRPO.

## Protocole

L’entraînement est étudié avec 152 paires question-réponse puis évalué sur LoCoMo, MSC et LongMemEval, pour plusieurs tailles de modèles entre 3 et 14 milliards de paramètres.

## Résultats des auteurs

Les auteurs rapportent une généralisation à différentes familles de questions. Les décisions de gestion apprises et les contenus stockés évoluent par deux mécanismes distincts.

## Limites

Récompenser seulement la réponse finale peut masquer des destructions de connaissances utiles à une autre question.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Croiser gestionnaire appris ou à règles et lecteur appris ou fixe. Après chaque suppression, poser de nouveau une ancienne question et vérifier si une donnée sans rapport a disparu.

## Liens

À comparer : [[toolformer]], [[proximal-policy-optimization]], [[archer]]
