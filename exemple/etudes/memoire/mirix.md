---
type: etude
resume: "Répartit des souvenirs personnels multimodaux entre plusieurs mémoires spécialisées."
maj: 2026-12-27
sujets: [mémoire]
---
# MIRIX

MIRIX: Multi-Agent Memory System for LLM-Based Agents, 2025. [arXiv 2507.07957](https://arxiv.org/abs/2507.07957)

**Question :** Comment retrouver une information personnelle dispersée dans des conversations et des milliers de captures d’écran ?

## Fonctionnement

La mémoire se répartit entre noyau, épisodes, connaissances sémantiques, procédures, ressources et coffre de connaissances. Des agents traitent les observations et choisissent les catégories utiles pour répondre à une requête.

## Protocole

Le travail combine ScreenshotVQA, avec des séquences proches de 20 000 captures haute résolution, et une évaluation conversationnelle sur LoCoMo.

## Résultats des auteurs

Les auteurs donnent un avantage de 35 % en précision face à leur référence RAG sur ScreenshotVQA et étudient le coût de stockage.

## Limites

L’observation continue de l’écran expose des informations de tiers. La spécialisation multiplie les lieux où une donnée corrigée ou supprimée peut subsister.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Importer des captures synthétiques avec un code temporaire et un changement de préférence. Suivre chaque copie jusqu’à son retrait et comparer au stockage de captures sans extraction.

## Liens

Logiciel : [[mirix-logiciel]]

À comparer : [[mem0]], [[memgpt]], [[a-mem]]
