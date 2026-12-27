---
type: etude
resume: "Suit l’évolution des souvenirs de dialogue dans des chronologies liées."
maj: 2026-12-27
sujets: [mémoire]
---
# THEANINE et TeaFarm

Towards Lifelong Dialogue Agents via Timeline-based Memory Management, 2024. [arXiv 2406.10996](https://arxiv.org/abs/2406.10996)

**Question :** Comment représenter l’évolution d’une préférence sans jeter l’information qui expliquait sa version antérieure ?

## Fonctionnement

Conserver les souvenirs et les relier suivant leur ordre temporel et leurs liens de cause à effet. Une requête récupère une suite d’événements pertinents pour guider la génération. TeaFarm crée des contrôles contrefactuels.

## Protocole

L’étude évalue la génération de réponses tenant compte de souvenirs passés et confronte les sorties à des variantes qui changent l’histoire pertinente.

## Résultats des auteurs

Les auteurs rapportent une meilleure intégration des épisodes antérieurs. Les contrefactuels aident à distinguer recours effectif au passé et réponse générique.

## Limites

La conservation sans retrait soulève des difficultés de volume et de suppression. Les liens de cause à effet peuvent être hypothétiques.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Construire deux conversations qui diffèrent par un événement intermédiaire. Vérifier que seules les réponses dépendant de cet événement changent et que le système cite sa date.

## Liens

À comparer : [[resume-recursif-des-dialogues]], [[memochat]], [[memtree]]
