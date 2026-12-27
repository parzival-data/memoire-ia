---
type: etude
resume: "Réutilise les prédictions d’un ancien modèle pour préserver ses sorties durant l’ajout d’une tâche."
maj: 2026-12-27
sujets: [poids]
---
# Learning without Forgetting

Learning without Forgetting, 2016. [arXiv 1606.09282](https://arxiv.org/abs/1606.09282)

**Question :** Que peut-on préserver d’une ancienne tâche quand ses données d’entraînement ne sont plus disponibles ?

## Fonctionnement

Produire les anciennes sorties sur les nouvelles entrées avant modification. Ajouter la tête de la nouvelle tâche puis optimiser à la fois ses étiquettes et la proximité aux anciennes distributions de sortie.

## Protocole

Expériences de transfert entre jeux de classification visuelle. Les références comprennent extraction de caractéristiques, ajustement classique et apprentissage conjoint lorsque les données sont disponibles.

## Résultats des auteurs

La méthode préserve mieux les anciennes capacités qu’un ajustement naïf dans plusieurs configurations sans devoir conserver tout l’ancien jeu de données.

## Limites

Si les nouvelles entrées couvrent mal le domaine antérieur, elles transmettent peu d’information sur les décisions à préserver.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Comparer des tâches proches puis éloignées avec le même nombre d’exemples. Mesurer l’ancienne précision sur un jeu indépendant tenu à l’écart de la distillation.

## Liens

À comparer : [[lora]], [[deepseek-r1-et-r1-zero]], [[archer]]
