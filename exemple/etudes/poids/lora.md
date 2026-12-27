---
type: etude
resume: "Adapte un modèle en apprenant une correction matricielle de faible rang."
maj: 2026-12-27
sujets: [poids]
---
# LoRA

LoRA: Low-Rank Adaptation of Large Language Models, 2021. [arXiv 2106.09685](https://arxiv.org/abs/2106.09685)

**Question :** Quel rang de correction matricielle suffit pour adapter un grand modèle à une tâche donnée ?

## Fonctionnement

Geler la matrice initiale et entraîner deux facteurs dont le produit fournit la correction. Le rang détermine la capacité de mise à jour. Pour l’inférence, la correction peut être intégrée aux poids ou conservée comme adaptateur séparé.

## Protocole

Études sur plusieurs familles de Transformers, dont RoBERTa, DeBERTa et GPT, avec comparaison à l’ajustement intégral et à d’autres adaptations économes.

## Résultats des auteurs

Les auteurs montrent qu’un nombre réduit de paramètres entraînables peut atteindre des performances proches ou supérieures dans leurs configurations.

## Limites

Un adaptateur modifie le calcul et n’offre pas un historique de faits. Le rang optimal et les modules à adapter dépendent de la tâche.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Conserver une version de base et deux adaptateurs par domaine. Mesurer gains sur le domaine, régression générale et retour exact au comportement de base après retrait.

## Liens

À comparer : [[learning-without-forgetting]], [[deepseek-r1-et-r1-zero]], [[archer]]
