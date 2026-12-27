---
type: etude
resume: "Sépare faits observés, expériences de l’agent et conclusions révisables."
maj: 2026-12-27
sujets: [mémoire]
---
# Hindsight

Hindsight is 20/20: Building Agent Memory that Retains, Recalls, and Reflects, 2025. [arXiv 2512.12818](https://arxiv.org/abs/2512.12818)

**Question :** Que gagne-t-on en séparant le récit d’un événement, l’expérience de l’agent et les croyances qu’il en déduit ?

## Fonctionnement

La rétention normalise les événements et les entités. Le rappel combine plusieurs voies de recherche dont le temps et les liens. La réflexion synthétise des éléments en tenant compte du point de vue de la banque de mémoire.

## Protocole

Les expériences sur LongMemEval et LoCoMo comparent plusieurs modèles et une référence qui reçoit tout le contexte.

## Résultats des auteurs

Avec le modèle ouvert de 20 milliards de paramètres étudié, les auteurs annoncent une progression de 39 % à 83,6 % de précision sur LongMemEval par rapport au contexte intégral.

## Limites

Une comparaison à modèle identique ne garantit pas un budget de traitement identique. Une opinion répétée reste une inférence.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Insérer un fait, une interprétation, puis un démenti. Vérifier le retrait de l’interprétation et la citation de l’événement initial sans contaminer une autre banque.

## Liens

Logiciel : [[hindsight-logiciel]]

À comparer : [[mem0]], [[memgpt]], [[a-mem]]
