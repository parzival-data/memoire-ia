---
type: etude
resume: "Introduit le Transformer et l’attention comme principale opération d’échange entre positions d’une séquence."
maj: 2026-12-27
sujets: [neuronal]
---
# Attention Is All You Need

Attention Is All You Need, 2017. [arXiv 1706.03762](https://arxiv.org/abs/1706.03762)

**Question :** Quel mécanisme permet à chaque position d’une séquence d’intégrer le contenu de positions éloignées ?

## Fonctionnement

Les projections produisent requêtes, clés et valeurs. Chaque tête compare les requêtes aux clés puis combine les valeurs. Des couches de transformation, connexions résiduelles et signaux de position complètent les blocs.

## Protocole

Évaluation initiale en traduction anglais-allemand et anglais-français, avec analyses de variantes et transfert à l’analyse syntaxique.

## Résultats des auteurs

L’article rapporte des gains de qualité et de parallélisation dans les conditions d’apprentissage de l’époque et documente les composants de l’architecture.

## Limites

L’attention opère sur des représentations accessibles au calcul. Elle n’assure pas une mémoire durable d’une conversation précédente.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Conserver le modèle intact puis comparer requêtes avec contexte courant, contexte vidé et contexte restauré depuis un journal. Relier la variation de réponse au contenu réellement présent.

## Liens

À comparer : [[titans]], [[reseaux-de-hopfield-modernes]], [[meta-apprentissage-a-memoire-augmentee]]
