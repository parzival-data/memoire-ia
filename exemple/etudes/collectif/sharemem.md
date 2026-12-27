---
type: etude
resume: "Étudie le transfert d’expériences entre utilisateurs sans confondre leurs préférences."
maj: 2026-12-27
sujets: [collectif]
---
# ShareMem

Learning from Others, Acting for You: Cross-User Memory Sharing for LLM Agents, 2026. [arXiv 2609.32511](https://arxiv.org/abs/2609.32511)

**Question :** Comment réutiliser l’expérience d’un autre utilisateur sans reprendre ses préférences individuelles ?

## Fonctionnement

Une voie combine les expériences locales et communes sous un budget d’entrées partagé. Une voie liée à l’utilisateur conserve les préférences consultables au départ ou à l’initiative de l’agent.

## Protocole

Les auteurs emploient quatre modèles sur Mind2Web, VitaBench 2.0 et MemoryCode. Les mesures portent sur étapes web, réussite personnalisée et programmation multi-session.

## Résultats des auteurs

Ils observent les bénéfices les plus nets lorsque l’historique individuel manque de cas pertinents. La qualité des sources et les interférences limitent le transfert.

## Limites

Le gain de performance ne tranche pas la question de l’autorisation d’exporter les données d’un autre utilisateur.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Créer deux profils aux habitudes incompatibles mais ayant une procédure technique commune. Tester le transfert de la procédure et compter les préférences étrangères reproduites.

## Liens

À comparer : [[aim]], [[shared-selective-persistent-memory]], [[aecg]]
