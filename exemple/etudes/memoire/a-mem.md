---
type: etude
resume: "Étudie l’organisation évolutive de souvenirs sous forme de notes associées."
maj: 2026-12-27
sujets: [mémoire]
---
# A-MEM

A-MEM: Agentic Memory for LLM Agents, 2025. [arXiv 2502.12110](https://arxiv.org/abs/2502.12110)

**Question :** Une nouvelle observation peut-elle améliorer la manière de retrouver des observations plus anciennes ?

## Fonctionnement

Une observation devient une note dotée de description contextuelle, mots-clés, étiquettes et représentation vectorielle. Des voisines sont recherchées. Un modèle propose des liens et peut faire évoluer le contexte des notes anciennes.

## Protocole

Les auteurs comparent le dispositif à plusieurs mémoires sur des dialogues longs, notamment LoCoMo, avec six modèles de base et des ablations des mécanismes de liaison et d’évolution.

## Résultats des auteurs

Ils observent des améliorations sur les tâches étudiées et une contribution des opérations d’organisation. Les effets dépendent de la classe de question et du modèle.

## Limites

Des inférences ajoutées après coup peuvent devenir indiscernables des observations si les versions ne sont pas conservées.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Geler les citations originales et versionner les enrichissements. Comparer index plat, liens seuls et liens avec révision sur des questions exigeant deux sources éloignées.

## Liens

Logiciel : [[a-mem-logiciel]]

À comparer : [[theanine-et-teafarm]], [[memtree]], [[memgpt]]
