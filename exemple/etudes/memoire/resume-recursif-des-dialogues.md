---
type: etude
resume: "Actualise une synthèse persistante avec chaque nouveau bloc de conversation."
maj: 2026-12-27
sujets: [mémoire]
---
# Résumé récursif des dialogues

Recursively Summarizing Enables Long-Term Dialogue Memory in Large Language Models, 2023. [arXiv 2308.15022](https://arxiv.org/abs/2308.15022)

**Question :** Que perd une synthèse réécrite à chaque session par rapport à un historique intégral ?

## Fonctionnement

Le modèle reçoit la synthèse antérieure et les échanges suivants, puis produit une nouvelle mémoire textuelle. Un appel de génération utilise cette mémoire avec les derniers tours pour répondre. Le cycle se répète au-delà du contexte initial.

## Protocole

Les auteurs testent la conversation longue et étudient la qualité des réponses en présence d’une mémoire résumée.

## Résultats des auteurs

Le travail décrit une amélioration de la continuité conversationnelle avec des contextes dépassant la taille traitée directement par le modèle.

## Limites

Chaque compression peut supprimer une précision ou renforcer une erreur. La mémoire finale n’indique pas spontanément quelle phrase initiale étaye un fait.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Faire résumer dix fois une suite contenant quantités, négations et réserves. Mesurer les dérives après chaque passage et comparer à une synthèse régénérée depuis les sources.

## Liens

À comparer : [[memochat]], [[theanine-et-teafarm]], [[a-mem]]
