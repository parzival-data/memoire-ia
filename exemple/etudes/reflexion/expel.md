---
type: etude
resume: "Distingue règles générales extraites d’expériences et exemples de trajectoires réutilisables."
maj: 2026-12-27
sujets: [réflexion]
---
# ExpeL

ExpeL: LLM Agents Are Experiential Learners, 2023. [arXiv 2308.10144](https://arxiv.org/abs/2308.10144)

**Question :** Dans quels cas l’agent profite-t-il davantage d’un exemple résolu que d’une règle tirée de plusieurs tentatives ?

## Fonctionnement

Collecter des essais et leurs résultats. Comparer succès et échecs pour produire des enseignements, puis les modifier ou les retirer au fil de l’expérience. Rappeler aussi des trajectoires similaires pour guider la résolution.

## Protocole

Études sur HotpotQA, FEVER et ALFWorld avec analyse du rôle des exemples et des leçons, puis essais de transfert.

## Résultats des auteurs

Les auteurs observent des progrès au fil des expériences. Le poids relatif des exemples et des enseignements varie entre raisonnement documentaire et action incarnée.

## Limites

La qualité des règles dépend de la diversité des expériences et du nombre de retours corrects. Les conditions d’échec peuvent être omises.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : Employer le même agent avec exemples seuls, règles seules et combinaison. Réserver un domaine où la règle dominante du domaine initial devient trompeuse.

## Liens

À comparer : [[reflexion-article]], [[reasoningbank]], [[self-refine]]
