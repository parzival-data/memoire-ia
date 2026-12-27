---
type: etude
resume: "Apprend au modèle à produire des données et décisions qui conduisent à sa propre adaptation paramétrique."
maj: 2026-12-27
sujets: [poids]
---
# SEAL, Self-Adapting Language Models

Self-Adapting Language Models, 2025. [arXiv 2506.10943](https://arxiv.org/abs/2506.10943)

**Question :** Un modèle peut-il produire lui-même des données qui rendent sa prochaine mise à jour plus efficace ?

## Fonctionnement

Le modèle génère une auto-édition, par exemple des données d’entraînement reformulées. Une boucle interne met à jour les poids. Une boucle externe utilise le succès après adaptation comme récompense pour apprendre à produire ces éditions.

## Protocole

Expériences d’incorporation de nouvelles connaissances et de généralisation à partir de quelques démonstrations, avec évaluation après adaptation.

## Résultats des auteurs

Les auteurs montrent que les éditions apprises peuvent améliorer la performance des mises à jour dans ces cadres.

## Limites

La modification persiste dans les poids et peut interférer avec d’autres connaissances. Le calcul demande plusieurs entraînements et une évaluation indépendante.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Comparer auto-édition, texte brut et mémoire externe avec une même information nouvelle. Mesurer acquisition, rétention des anciens faits, coût et réversibilité.

## Liens

À comparer : [[lora]], [[self-instruct]], [[constitutional-ai]]
