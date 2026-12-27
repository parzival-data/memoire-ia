---
type: etude
resume: "Organise le développement logiciel par rôles et livrables intermédiaires standardisés."
maj: 2026-12-27
sujets: [équipe]
---
# MetaGPT

MetaGPT: Meta Programming for A Multi-Agent Collaborative Framework, 2023. [arXiv 2308.00352](https://arxiv.org/abs/2308.00352)

**Question :** Des livrables structurés limitent-ils les pertes d’information entre rédaction des exigences, conception et réalisation ?

## Fonctionnement

Des agents de spécification, conception et réalisation produisent des artefacts structurés. Chaque étape consomme les sorties attendues de l’étape précédente. Les documents et les interfaces servent de support de coordination.

## Protocole

Les auteurs évaluent la génération de logiciels sur des tâches de développement et la comparent à d’autres collectifs conversationnels.

## Résultats des auteurs

Ils rapportent des solutions plus cohérentes dans les scénarios étudiés et décrivent le rôle des procédures de travail dans la circulation des informations.

## Limites

Une spécification fausse peut devenir l’autorité de toute l’équipe. Une organisation séquentielle ralentit certaines petites tâches.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Changer une exigence après rédaction de l’interface. Vérifier quels artefacts sont invalidés et compter les tests en échec avant et après propagation.

## Liens

Logiciel : [[metagpt-logiciel]]

À comparer : [[debat-et-factualite-des-modeles-de-langue]], [[multi-agent-debate-mad]], [[camel]]
