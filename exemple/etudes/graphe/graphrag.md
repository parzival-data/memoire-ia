---
type: etude
resume: "Répond à des questions portant sur les thèmes globaux d’une collection documentaire."
maj: 2026-12-27
sujets: [graphe]
---
# GraphRAG

From Local to Global: A Graph RAG Approach to Query-Focused Summarization, 2024. [arXiv 2404.16130](https://arxiv.org/abs/2404.16130)

**Question :** Une question sur l’ensemble d’un corpus exige-t-elle une représentation de ses communautés thématiques ?

## Fonctionnement

Extraire entités et relations, partitionner le graphe en communautés hiérarchiques et résumer chacune. Pour une requête globale, produire des réponses partielles à partir des résumés puis les agréger après classement.

## Protocole

Les auteurs comparent leur approche à des recherches vectorielles et à des synthèses de référence sur des transcriptions de podcasts et des articles de presse, avec jugements comparatifs automatiques.

## Résultats des auteurs

Les réponses globales sont préférées pour couverture et diversité dans les corpus expérimentés. Le papier analyse aussi les compromis entre granularité et coût.

## Limites

La préférence d’un juge pour une réponse détaillée peut favoriser la longueur. La construction et la mise à jour des communautés ont un coût.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Préparer des questions globales et des questions portant sur une citation précise. Mesurer couverture des thèmes, fidélité des citations et coût de réindexation après modification de 1 % des documents.

## Liens

Logiciel : [[microsoft-graphrag]]

À comparer : [[grag]], [[hipporag]], [[hipporag-2]]
