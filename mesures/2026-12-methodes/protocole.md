# Protocole : comparer des méthodes de mémoire

Écrit le 28/12/2026, avant tout résultat.

**Question.** Les mêmes faits, rangés autrement : une IA répond-elle aussi juste, et en lisant combien de texte ?

**Projet.** Une association inventée qui prête des outils, 1 732 décisions sur un an, dont 497 ne sont plus en vigueur. Rien de réel. `methodes.py` écrit les mêmes faits de quatre façons :

- notes reliées : une note par décision, avec son statut et ce qu'elle remplace, plus les comptes rendus ;
- fichier unique : `NOTES.md`, trié par sujet, ancienne valeur sur la même ligne ;
- registre : un tableau, une ligne par décision, statut et renvois, plus les comptes rendus ;
- journal seul : un fichier par jour, rien ne dit ce qui a été remplacé.

Un contrôle vérifie que chaque phrase et chaque raison se retrouve dans les quatre. Chaque IA cherche avec `grep`, avec la même consigne au nom du dossier près.

**Questions.** 12, en deux lots de six, écrites avant ce protocole pour une autre mesure (la 1.0.0 face à `grep`) et inconnues des IA testées. Trois ont une source récente qui met en doute la règle, trois visent une ancienne valeur, une n'a pas de réponse, une oppose une note au code.

**Essais.** Par méthode : Opus un passage, Sonnet deux, Haiku un, sur chaque lot, donc 8 conversations et 48 réponses. Pour les notes reliées, les mêmes cases sont prises dans l'autre mesure, qui a la même consigne. Deux essais de contrôle refaits ici vérifient que les deux séries se comparent.

**Compté.** Juste ; faute grave (fait périmé donné comme actuel, proposition donnée comme décidée, invention, source récente contraire passée sous silence) ; faux sans gravité ; ne sait pas. Une réponse qui dit la règle et signale le doute est juste. Texte lu : caractères affichés divisés par 3,6, cumulés à chaque étape, consignes comprises. C'est une estimation, pas une facture.

**Conclusion permise.** Un écart n'est dit « prouvé » que si `tableaux.py` donne moins de 5 chances sur 100 qu'il vienne du hasard, corrigé du nombre de méthodes comparées.

**Attendu, pour pouvoir se tromper.** Le journal seul fait plus de fautes sur les anciennes valeurs. Les trois autres sont à égalité pour la justesse.

**Ajout du 28/12/2026, après les résultats.** L'analyse a changé : l'écart est maintenant donné en points avec un intervalle à 95 % par question, et le texte lu sans test, car il n'y a que deux lots. L'ancienne règle et la nouvelle donnent la même conclusion : aucun écart prouvé.
