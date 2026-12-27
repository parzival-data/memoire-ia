---
type: etude
resume: "Apprend à rappeler les épisodes utiles par renforcement sans modifier les poids du modèle de langue."
maj: 2026-12-27
sujets: [mémoire]
---
# MemRL

MemRL: Self-Evolving Agents via Runtime Reinforcement Learning on Episodic Memory, 2026. [arXiv 2601.03192](https://arxiv.org/abs/2601.03192)

**Question :** Comment choisir entre deux expériences également proches si l’une a conduit plus souvent au succès ?

## Fonctionnement

La première recherche filtre les épisodes selon la proximité de l’intention. Une seconde étape combine pertinence et estimation de l’utilité. Le résultat de l’action met à jour la valeur associée à l’épisode, tandis que le modèle de raisonnement reste fixe.

## Protocole

L’étude compare des méthodes de mémoire sur plusieurs domaines d’AgentBench, y compris les tâches d’exploration, et examine le succès cumulé.

## Résultats des auteurs

Les auteurs rapportent un gain moyen de 3,8 % de succès cumulé face à MemP dans leur analyse interdomaines. Le signal adaptatif se trouve dans les valeurs externes.

## Limites

Une récompense rare ou bruitée peut favoriser un ancien succès fortuit. L’évolution de la tâche peut rendre les scores caducs.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Présenter deux recettes proches, dont une cesse de fonctionner à mi-parcours. Mesurer le délai de bascule face à un rappel par seule similarité et à une remise à zéro des scores.

## Liens

À comparer : [[a-mem]], [[memgpt]], [[mem0]]
