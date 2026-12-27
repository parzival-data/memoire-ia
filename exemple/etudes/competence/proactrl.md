---
type: etude
resume: "Apprend à décider quand chercher un souvenir ou une compétence pendant une tâche."
maj: 2026-12-27
sujets: [compétence]
---
# ProactRL

Ask Only When Needed: Proactive Retrieval from Memory and Skills for Experience-Driven Lifelong Agents, 2026. [arXiv 2604.20572](https://arxiv.org/abs/2604.20572)

**Question :** À quel moment un agent doit-il interrompre son action pour consulter sa mémoire ou ses compétences ?

## Fonctionnement

Les interactions alimentent des magasins de faits, d’épisodes et de compétences. La politique de recherche apprise par renforcement déclenche des consultations en fonction du besoin courant, puis poursuit l’action dans l’environnement.

## Protocole

Les auteurs comparent le succès des tâches et le nombre de tours d’interaction entre agents dotés de politiques de rappel différentes.

## Résultats des auteurs

Ils annoncent jusqu’à 32 % de gain relatif de réussite et une baisse de plus de 33 % des tours dans leurs comparaisons. Les maxima ne décrivent pas chaque contexte.

## Limites

Le compromis dépend du prix d’une consultation et de celui d’une erreur évitable. Une politique trop économe peut manquer un changement important.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Construire trois groupes de tâches où le rappel est indispensable, utile ou perturbant. Mesurer les consultations superflues et les occasions de rappel manquées.

## Liens

À comparer : [[voyager]], [[memcryst]], [[lifemem]]
