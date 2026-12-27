---
type: etude
resume: "Explore des architectures programmées par un méta-agent à partir d’une archive d’essais."
maj: 2026-12-27
sujets: [évolution]
---
# Automated Design of Agentic Systems

Automated Design of Agentic Systems, 2024. [arXiv 2408.08435](https://arxiv.org/abs/2408.08435)

**Question :** Un méta-agent peut-il inventer une architecture qui reste utile une fois le modèle ou le domaine changé ?

## Fonctionnement

Le méta-agent reçoit des exemples d’architectures et de résultats, propose une stratégie en code, la corrige si nécessaire et la soumet à évaluation. L’archive permet la réutilisation et la diversification des mécanismes.

## Protocole

Les auteurs testent Meta Agent Search sur plusieurs problèmes de raisonnement et évaluent le transfert de solutions vers d’autres domaines et modèles.

## Résultats des auteurs

Des architectures découvertes conservent une partie de leur avantage dans les transferts étudiés.

## Limites

La recherche est tributaire des primitives disponibles et de la qualité des mesures. Un programme généré doit être évalué hors du processus de production.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Restreindre le générateur à des composants testés et garder l’évaluateur indépendant. Comparer la meilleure variante à une architecture manuelle sous le même plafond d’appels.

## Liens

Logiciel : [[adas]]

À comparer : [[aflow]], [[darwin-godel-machine]], [[gepa]]
