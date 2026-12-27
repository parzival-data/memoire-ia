---
type: etude
resume: "Programme une consolidation hors interaction pour réduire le bruit d’une mémoire bornée."
maj: 2026-12-27
sujets: [oubli]
---
# Sleep-Consolidated Memory

SCM: Sleep-Consolidated Memory with Algorithmic Forgetting for Large Language Models, 2026. [arXiv 2604.20943](https://arxiv.org/abs/2604.20943)

**Question :** Que devient le taux de rappel lorsque la consolidation doit éliminer du bruit dans un espace borné ?

## Fonctionnement

Une mémoire de travail limitée reçoit des éléments pondérés par importance. Deux étapes inspirées du sommeil lent et paradoxal réorganisent les souvenirs. Une règle de valeur détermine les oublis et un modèle interne suit l’état du système.

## Protocole

Les auteurs étudient rappel, bruit et latence sur des conversations contrôlées de dix tours et des collections de concepts de taille limitée.

## Résultats des auteurs

Ils rapportent une réduction du bruit de 90,9 % dans leur dispositif. Cette mesure est liée à leur définition des concepts pertinents et au protocole court.

## Limites

La métaphore du sommeil ne constitue pas un résultat neuroscientifique. Dix tours n’établissent pas la stabilité sur plusieurs mois.

## Pour un système d'agents

Spécifier séparément la baisse de priorité, l’invalidation, la compression et la suppression.

Test possible : Introduire un fait initialement sans utilité qui redevient décisif bien plus tard. Mesurer les pertes irréversibles pour plusieurs fréquences de consolidation et quotas de stockage.

## Liens

À comparer : [[sleepgate]], [[do-agents-need-to-sleep]], [[learning-what-to-remember]]
