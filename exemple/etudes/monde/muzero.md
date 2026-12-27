---
type: etude
resume: "Associe recherche arborescente et dynamique latente apprise pour choisir des actions."
maj: 2026-12-27
sujets: [monde]
---
# MuZero

Mastering Atari, Go, Chess and Shogi by Planning with a Learned Model, 2019. [arXiv 1911.08265](https://arxiv.org/abs/1911.08265)

**Question :** Quelles variables un agent doit-il apprendre à prédire pour planifier sans simulateur complet du monde ?

## Fonctionnement

Une fonction encode l’historique en état latent. Une dynamique prédit récompense et état suivant conditionnellement à l’action. Une tête estime politique et valeur. Une recherche de Monte-Carlo explore ces transitions puis fournit des cibles d’apprentissage.

## Protocole

Les auteurs étudient échecs, shogi, go et jeux Atari en comparant aux approches spécialisées et aux méthodes de renforcement existantes.

## Résultats des auteurs

Ils rapportent des performances comparables à AlphaZero dans les jeux de plateau étudiés et des progrès sur Atari, sans fournir au modèle de recherche une simulation complète des règles.

## Limites

Un modèle utile pour choisir un coup n’explique pas forcément le véritable état du monde. Les budgets de simulation changent le résultat.

## Pour un système d'agents

Séparer observations réelles, transitions prédites, politique d’action et signal de récompense.

Test possible : Réduire le nombre de simulations et allonger l’horizon prédit. Comparer erreurs de valeur, choix d’action et retour effectif après exécution.

## Liens

À comparer : [[planet]], [[dreamer]], [[dreamerv3]]
