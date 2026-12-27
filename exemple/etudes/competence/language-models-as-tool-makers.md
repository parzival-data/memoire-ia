---
type: etude
resume: "Sépare la création d’un outil réutilisable de son utilisation sur les requêtes suivantes."
maj: 2026-12-27
sujets: [compétence]
---
# Language Models as Tool Makers

Large Language Models as Tool Makers, 2023. [arXiv 2305.17126](https://arxiv.org/abs/2305.17126)

**Question :** Quand le coût de fabrication d’un outil par un modèle puissant est-il compensé par son réemploi ?

## Fonctionnement

Un modèle construit une fonction pour une famille de tâches, la valide sur des exemples et la met en réserve. Le modèle utilisateur sélectionne l’outil et lui fournit les arguments adaptés à chaque nouvelle demande.

## Protocole

Plusieurs tâches de raisonnement, notamment issues de BIG-Bench, servent à comparer les couples de modèles et le coût de création puis d’utilisation.

## Résultats des auteurs

Dans les essais rapportés, une combinaison GPT-4 pour la fabrication et GPT-3.5 pour l’utilisation atteint une performance comparable à GPT-4 dans les deux rôles à moindre coût.

## Limites

Un outil mis en cache peut sembler applicable à un problème voisin dont les hypothèses diffèrent. Sa validation doit concerner aussi les entrées hors domaine.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Créer un lot contenant des cas proches mais incompatibles avec la fonction. Mesurer sélection correcte, abstention, coût amorti et stabilité au changement de version.

## Liens

À comparer : [[voyager]], [[inducing-programmatic-skills]], [[spem]]
