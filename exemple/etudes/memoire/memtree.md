---
type: etude
resume: "Insère progressivement les souvenirs dans un arbre dont les niveaux changent de degré d’abstraction."
maj: 2026-12-27
sujets: [mémoire]
---
# MemTree

From Isolated Conversations to Hierarchical Schemas: Dynamic Tree Memory Representation for LLMs, 2024. [arXiv 2410.14052](https://arxiv.org/abs/2410.14052)

**Question :** Jusqu’où un arbre de synthèses peut-il s’adapter à l’arrivée progressive de nouvelles informations ?

## Fonctionnement

Comparer la représentation d’une nouvelle entrée à celles des nœuds existants. Choisir une branche ou en créer une, puis actualiser le contenu des ancêtres. Les niveaux supérieurs regroupent les thèmes et les feuilles préservent les détails.

## Protocole

Les auteurs comparent des dispositifs de mémoire pour des conversations et des questions sur des documents structurés.

## Résultats des auteurs

Ils signalent des améliorations sur les tâches qui nécessitent une organisation hiérarchique des connaissances.

## Limites

L’ordre des insertions influence la structure. Un même événement peut relever de plusieurs branches et un résumé erroné peut affecter de nombreuses recherches.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Insérer le même corpus dans trois ordres. Comparer profondeur, stabilité des voisins, rappel des exceptions et nombre d’ancêtres à reconstruire après correction.

## Liens

À comparer : [[memgpt]], [[theanine-et-teafarm]], [[a-mem]]
