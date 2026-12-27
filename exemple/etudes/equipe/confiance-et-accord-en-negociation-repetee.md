---
type: etude
resume: "Sépare l’identification d’un interlocuteur peu fiable et la capacité effective à obtenir un accord."
maj: 2026-12-27
sujets: [équipe]
---
# Confiance et accord en négociation répétée

Knowing Whom to Trust is not Enough: The Trust--Agreement Gap in Repeated Multi-Party LLM Negotiation, 2026. [arXiv 2610.31971](https://arxiv.org/abs/2610.31971)

**Question :** Le fait d’identifier un négociateur peu fiable suffit-il pour parvenir plus souvent à un accord ?

## Fonctionnement

Des agents négocient à plusieurs reprises. L’un tente secrètement de faire échouer l’accord. Après chaque partie, les autres mettent à jour des estimations bilatérales conservées pour les tours suivants.

## Protocole

Comparaison de politiques sans confiance, avec estimation disponible et avec instructions explicites sur son utilisation. L’évaluation sépare identification et taux d’accord.

## Résultats des auteurs

L’adversaire peut être reconnu rapidement sans amélioration constante de l’accord. Les gains atteignent 23 points de pourcentage dans certaines conditions de guidage explicite.

## Limites

Une mauvaise réputation peut persister après un changement de comportement. La réussite d’un accord ne mesure pas l’équité de la répartition.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Changer secrètement le rôle perturbateur à mi-parcours. Relever délai de réhabilitation, erreurs de suspicion, taux d’accord et gain de chaque partie.

## Liens

À comparer : [[agenticpay]], [[autoagents]], [[multi-agent-debate-mad]]
