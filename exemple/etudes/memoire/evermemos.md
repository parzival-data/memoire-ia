---
type: etude
resume: "Propose un cycle de formation d’épisodes, de consolidation thématique et de reconstruction du contexte."
maj: 2026-12-27
sujets: [mémoire]
---
# EverMemOS

EverMemOS: A Self-Organizing Memory Operating System for Structured Long-Horizon Reasoning, 2026. [arXiv 2601.02163](https://arxiv.org/abs/2601.02163)

**Question :** Comment distinguer les intentions futures à durée limitée des traits stables d’un profil ?

## Fonctionnement

Les MemCells regroupent traces épisodiques, faits atomiques et signaux prospectifs à validité limitée. Les MemScenes réunissent les éléments par thème et alimentent les profils. Le rappel reconstruit un contexte ciblé depuis ces scènes.

## Protocole

Les auteurs testent LoCoMo et LongMemEval et présentent des cas de profilage et d’anticipation. La fiche décrit le système de l’article, dont l’implémentation actuelle peut différer.

## Résultats des auteurs

Ils rapportent des gains sur les deux bancs de dialogue et illustrent le traitement d’informations futures à validité limitée.

## Limites

Une anticipation peut être annulée. La cohérence du profil ne garantit pas que les projets futurs ont effectivement été réalisés.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Ajouter un rendez-vous reporté puis annulé. Vérifier la distinction entre projet, fait constaté et événement futur, avant et après consolidation.

## Liens

Logiciel : [[everos-anciennement-evermemos]]

À comparer : [[memgpt]], [[mem0]], [[mirix]]
