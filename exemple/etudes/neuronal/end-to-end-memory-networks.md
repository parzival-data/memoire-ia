---
type: etude
resume: "Remplace la sélection discrète de preuves par des lectures différentiables répétées."
maj: 2026-12-27
sujets: [neuronal]
---
# End-To-End Memory Networks

End-To-End Memory Networks, 2015. [arXiv 1503.08895](https://arxiv.org/abs/1503.08895)

**Question :** Des lectures successives peuvent-elles être apprises en connaissant seulement la bonne réponse ?

## Fonctionnement

Chaque phrase produit une représentation d’adressage et un contenu. L’attention pondère les contenus selon la question. La somme obtenue modifie la requête du saut suivant, puis un prédicteur génère la sortie.

## Protocole

Les auteurs testent des questions synthétiques de bAbI et la modélisation de langue. Le nombre de lectures et les schémas de partage de paramètres varient.

## Résultats des auteurs

Les lectures multiples améliorent les résultats sur plusieurs tâches avec supervision limitée aux réponses.

## Limites

Un poids d’attention élevé ne prouve pas qu’un fait était causalement indispensable à la prédiction.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Retirer les phrases les mieux pondérées, puis un groupe aléatoire de même taille. Comparer les variations d’exactitude pour un et plusieurs sauts.

## Liens

À comparer : [[neural-turing-machines]], [[compressive-transformer]], [[transformer-xl]]
