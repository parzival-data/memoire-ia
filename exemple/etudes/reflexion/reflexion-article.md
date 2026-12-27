---
type: etude
resume: "Transforme le retour d’une tentative en une note verbale utilisable au prochain essai."
maj: 2026-12-27
sujets: [réflexion]
---
# Reflexion

Reflexion: Language Agents with Verbal Reinforcement Learning, 2023. [arXiv 2303.11366](https://arxiv.org/abs/2303.11366)

**Question :** Quel bénéfice apporte une critique écrite de l’échec lorsque le modèle recommence la tâche ?

## Fonctionnement

Un acteur génère une trajectoire. Un évaluateur lui attribue un signal. Un module de réflexion interprète l’échec et rédige une leçon qui rejoint un tampon épisodique. L’acteur consulte ce tampon avant de recommencer.

## Protocole

Les expériences couvrent ALFWorld, HotpotQA et la programmation, avec plusieurs sources de feedback et des ablations de mémoire.

## Résultats des auteurs

Les auteurs rapportent notamment 91 % de pass@1 sur HumanEval dans leur protocole. Ce chiffre inclut le processus interne de tentative et de correction du système.

## Limites

Une critique peut rationaliser un échec mal diagnostiqué. Le nombre d’appels et l’accès à des tests influent sur la comparaison.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : Comparer reprise simple, critique sans stockage et critique persistante à nombre d’appels égal. Évaluer les correctifs sur des tests cachés distincts des tests de réflexion.

## Liens

Logiciel : [[reflexion-logiciel]]

À comparer : [[self-refine]], [[self-debugging]], [[expel]]
