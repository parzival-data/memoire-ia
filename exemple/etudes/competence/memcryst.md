---
type: etude
resume: "Organise un cycle entre mémoire d’épisodes et compétences avec modèle de langue figé."
maj: 2026-12-27
sujets: [compétence]
---
# MemCryst

Lifelong Context Adaptation through Bidirectional Memory-Skill Learning, 2026. [arXiv 2610.32295](https://arxiv.org/abs/2610.32295)

**Question :** Peut-on améliorer simultanément souvenirs et procédures sans ajuster le modèle qui les utilise ?

## Fonctionnement

Des épisodes récurrents servent à créer ou réviser des compétences. Le contexte associe faits et procédures. Les résultats modifient la priorité de rappel des entrées effectivement utilisées, sans réécriture automatique de leur contenu.

## Protocole

Dix configurations couvrent action, lecture de documents, dialogue, mathématiques et code. Les auteurs isolent l’effet de la mémoire, des compétences et de leur combinaison.

## Résultats des auteurs

Sur ALFWorld, la combinaison atteint 63,17 % de réussite contre 59,83 % pour la mémoire seule et 50,50 % pour les compétences seules.

## Limites

Une stratégie souvent rappelée a plus d’occasions de recevoir des retours. Une boucle de confirmation peut marginaliser une option rarement essayée.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Conserver un petit échantillon de rappels exploratoires. Comparer après rupture de contexte les taux de récupération d’une compétence jusque-là défavorisée.

## Liens

À comparer : [[voyager]], [[lifemem]], [[spem]]
