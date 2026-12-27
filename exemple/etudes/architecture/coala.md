---
type: etude
resume: "Propose un vocabulaire commun pour comparer les architectures d’agents de langue."
maj: 2026-12-27
sujets: [architecture]
---
# CoALA

Cognitive Architectures for Language Agents, 2023. [arXiv 2309.02427](https://arxiv.org/abs/2309.02427)

**Question :** Comment décrire avec les mêmes primitives un agent qui consulte ses souvenirs et un agent qui modifie son environnement ?

## Fonctionnement

La mémoire de travail expose l’état courant. La mémoire à long terme distingue faits, expériences et procédures. À chaque cycle, l’agent peut raisonner, récupérer une information, écrire dans sa mémoire ou agir dans le monde. La planification arbitre ces options.

## Protocole

Les auteurs reclassent des agents existants et mettent leurs opérations en regard des architectures cognitives symboliques.

## Résultats des auteurs

La grille révèle des choix indépendants, notamment la faculté d’écrire une trace et celle d’apprendre une nouvelle procédure.

## Limites

Une taxonomie ne prédit ni le meilleur routage ni la qualité d’une implémentation.

## Pour un système d'agents

Isoler le cycle de décision de la représentation des connaissances.

Test possible : Tracer chaque action avec son entrée, sa portée et son effet. Désactiver les écritures à modèle constant et mesurer la perte de transfert sur la session suivante.

## Liens

À comparer : [[integration-des-modeles-de-langue-et-architectures-cognitives]], [[global-workspace-agents]], [[act-r-et-soar-comparaison]]
