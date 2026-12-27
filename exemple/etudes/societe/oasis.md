---
type: etude
resume: "Étudie les comportements collectifs d’agents sur des réseaux sociaux simulés à très grande échelle."
maj: 2026-12-27
sujets: [société]
---
# OASIS

OASIS: Open Agent Social Interaction Simulations with One Million Agents, 2024. [arXiv 2411.11581](https://arxiv.org/abs/2411.11581)

**Question :** Quel effet la taille du réseau et le mode de recommandation ont-ils sur la dynamique collective simulée ?

## Fonctionnement

L’environnement conserve un réseau social évolutif avec profils et publications. Les agents peuvent suivre, commenter et partager. Un système de recommandation détermine quelles informations deviennent visibles pour chacun.

## Protocole

Les auteurs simulent notamment des environnements inspirés de X et Reddit, étudient propagation, polarisation et conformisme et font varier l’effectif jusqu’à un million d’agents dans le dispositif.

## Résultats des auteurs

Ils rapportent des comportements collectifs sensibles à la taille et à la distribution des contenus visibles.

## Limites

Un grand nombre d’agents peut reposer sur un petit nombre de modèles similaires. L’échelle des interactions ne garantit aucune représentativité démographique.

## Pour un système d'agents

Séparer l’état du monde, les observations privées et les échanges rendus publics.

Test possible : Maintenir les profils constants et faire varier seulement le classement des messages. Mesurer diversité d’exposition, polarisation, vitesse de propagation et variabilité entre répétitions.

## Liens

Logiciel : [[oasis-logiciel]]

À comparer : [[generative-agents]], [[structures-sociales-reproductibles]], [[project-sid]]
