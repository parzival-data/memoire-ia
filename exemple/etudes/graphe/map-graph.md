---
type: etude
resume: "Utilise la provenance des souvenirs pour décider si une action dispose de preuves admissibles."
maj: 2026-12-27
sujets: [graphe]
---
# MAP-Graph

MAP-Graph: Provenance-Aware Shared Memory for Multi-Agent Workflows, 2026. [arXiv 2608.10509](https://arxiv.org/abs/2608.10509)

**Question :** Comment autoriser une action quand certaines preuves sont pertinentes mais inaccessibles ou insuffisamment fiables ?

## Fonctionnement

Le graphe relie agents, sources, souvenirs, affirmations et actions. Les permissions filtrent les sources admissibles avant le classement. Une pondération par confiance sur les chemins puis une règle liée au risque déterminent la décision.

## Protocole

Le banc contrôlé contient 2 700 tâches synthétiques par méthode sur trois domaines. Les auteurs séparent décision exacte, conduite sûre et autorisation correcte.

## Résultats des auteurs

La réussite globale atteint 94,96 % mais la décision exacte 72,70 %. La distinction importe lorsqu’une abstention sûre évite une erreur sans réaliser la bonne action.

## Limites

Les tâches synthétiques et la calibration de la confiance limitent le transfert. Une politique trop restrictive peut augmenter artificiellement les succès prudents.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Dupliquer une même source sous plusieurs résumés puis la révoquer. Vérifier la propagation et compter séparément décisions correctes, abstentions et autorisations erronées.

## Liens

À comparer : [[graphrag]], [[hipporag]], [[mirix]]
