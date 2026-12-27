---
type: etude
resume: "Évalue l’extraction sélective de souvenirs conversationnels et une variante enrichie par graphe."
maj: 2026-12-27
sujets: [mémoire]
---
# Mem0

Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory, 2025. [arXiv 2504.19413](https://arxiv.org/abs/2504.19413)

**Question :** Quel compromis entre précision, coût de lecture et délai obtient-on en extrayant des faits plutôt qu’en relisant tout le dialogue ?

## Fonctionnement

À partir du dialogue récent et d’un résumé, le modèle propose des informations candidates. Des souvenirs proches sont retrouvés pour décider de les ajouter, modifier, supprimer ou laisser intacts. Une variante structure aussi les relations.

## Protocole

Comparaisons sur LoCoMo pour questions simples, temporelles, à plusieurs sauts et ouvertes. Les auteurs mesurent qualité, coût en jetons et latence.

## Résultats des auteurs

Ils annoncent un gain relatif de 26 % sur leur mesure par juge automatique contre la solution OpenAI évaluée. La variante graphe améliore plus modestement le résultat global.

## Limites

Le juge et les réglages des références peuvent modifier le classement. Les chiffres caractérisent une version de recherche.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Rejouer les mêmes dialogues avec faits seuls, graphe et historique intégral. Faire noter séparément les corrections, les omissions et la fidélité à la source par des lecteurs indépendants.

## Liens

Logiciel : [[mem0-logiciel]]

À comparer : [[memoryos]], [[memgpt]], [[mirix]]
