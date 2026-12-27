---
type: etude
resume: "Adapte la génération de programmes en augmentant progressivement la complexité des consignes d’entraînement."
maj: 2026-12-27
sujets: [poids]
---
# WizardCoder

WizardCoder: Empowering Code Large Language Models with Evol-Instruct, 2023. [arXiv 2306.08568](https://arxiv.org/abs/2306.08568)

**Question :** La génération progressive d’exercices plus difficiles améliore-t-elle les programmes produits par un modèle spécialisé ?

## Fonctionnement

La méthode adapte Evol-Instruct au code. Un modèle transforme des demandes en problèmes plus exigeants, produit un corpus d’instructions et de solutions puis ajuste les paramètres du modèle cible.

## Protocole

Évaluation sur HumanEval, HumanEval+, MBPP et DS-1000 avec comparaison aux modèles de code disponibles lors de l’étude.

## Résultats des auteurs

Les auteurs rapportent des améliorations sur les bancs de programmation, notamment HumanEval et sa variante renforcée par des tests additionnels.

## Limites

La réussite d’une fonction isolée n’établit pas qu’un agent saura gérer un dépôt, un plan et des dépendances sur plusieurs sessions.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Évaluer ancien et nouveau modèle sur des variantes inédites de petites fonctions puis sur des tickets multi-fichiers. Contrôler le recouvrement entre données générées et tests.

## Liens

À comparer : [[lora]], [[self-instruct]], [[synaptic-intelligence]]
