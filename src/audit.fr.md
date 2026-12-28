# Audit de la mémoire

À faire seulement quand un humain le demande ou l'accepte. But : trouver les notes devenues fausses que rien ne relie à la règle qui les contredit. Une recherche par mots en laisse passer : une note fausse dit souvent la chose avec d'autres mots, au milieu d'un autre sujet.

- **Audit complet** : toutes les notes. Après plusieurs décisions nouvelles, ou la première fois.
- **Audit court** : les notes changées depuis le dernier audit. Il ne compare pas les anciennes notes aux décisions nouvelles, et peut manquer deux notes qui se contredisent si une seule a changé.

1. **Laisser le programme commencer.** `memoire verifier` : relis chaque note signalée.
2. **Lister les règles.** `memoire relire 1` (audit court : `memoire relire --changees 1`) commence par les décisions et règles en vigueur, une ligne chacune.
3. **Tout lire.** Continue page par page jusqu'à la dernière : le texte entier, une ligne par note. Ne filtre pas par mots, ne te contente pas des résumés ou des titres.
4. **Comparer.** Pour chaque note : une règle en vigueur l'interdit-elle, change-t-elle son chiffre, son jour, son lieu, sa personne ou son calcul ? Une autre note donne-t-elle une valeur différente pour la même chose ? Audit court : pour un lieu, un nombre ou une date qui sert ailleurs, cherche par mots dans les anciennes notes.
5. **Trier.** Une exception écrite, un fait passé ou une archive n'est pas une erreur. Dans le doute, signale sans corriger.
6. **Corriger.** Si une décision en vigueur tranche, corrige la note : texte, `resume` et titre. Ajoute la décision à son `depend_de`, puis `memoire revu <notes>` : le programme suivra ce lien. Si deux notes se contredisent sans décision, ou si une décision est en cause, n'invente rien : à trancher.
7. **Contrôler.** Rouvre chaque fichier corrigé en entier. L'ancienne valeur ne doit rester ni dans le texte, ni dans le `resume`, ni dans le titre. Un remplacement automatique s'arrête souvent au résumé.
8. **Rendre compte.** Chaque note corrigée avec sa règle, ce qui reste à trancher, et ce que tu n'as pas lu.
9. **Noter l'audit.** `memoire audit --fait complet` (ou `--fait court`), seulement si tout a été lu : l'outil saura quand proposer le suivant.
