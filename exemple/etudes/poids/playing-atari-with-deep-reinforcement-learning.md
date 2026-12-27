---
type: etude
resume: "Apprend directement depuis les pixels une estimation de la valeur des actions."
maj: 2026-12-27
sujets: [poids]
---
# Playing Atari with Deep Reinforcement Learning

Playing Atari with Deep Reinforcement Learning, 2013. [arXiv 1312.5602](https://arxiv.org/abs/1312.5602)

**Question :** Un réseau peut-il apprendre à estimer la valeur d’une action depuis les seules images et récompenses du jeu ?

## Fonctionnement

Le système regroupe les images récentes, calcule une valeur par action et choisit entre exploration et exploitation. Les transitions rejoignent un tampon. L’apprentissage échantillonne des lots et réduit l’erreur temporelle de prédiction.

## Protocole

Le rapport initial traite sept jeux Atari avec une architecture commune. Les évaluations comparent les scores obtenus aux références disponibles à l’époque.

## Résultats des auteurs

Le texte annonce de meilleurs résultats que les approches précédentes sur six jeux et un dépassement de l’expert humain de référence sur trois.

## Limites

Le tampon alimente des gradients. Il ne s’agit pas d’un journal sémantique que l’agent peut interroger. Les protocoles Atari ont évolué depuis cette étude.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Comparer les mises à jour sur flux ordonné et sur transitions mélangées, avec même nombre d’exemples. Mesurer dispersion des retours et instabilité de la valeur.

## Liens

À comparer : [[deep-reinforcement-learning-from-human-preferences]], [[toolformer]], [[proximal-policy-optimization]]
