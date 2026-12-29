# L'essai le plus complet, 29 décembre 2026

Trois outils face à de simples notes : `memoire` (222de09), sa version allégée (5261475) et `memo` (c7bbf02), un petit outil de recherche jamais publié. Sonnet et Haiku.

| Fichier | Contenu |
| --- | --- |
| `questions.json` | Les 48 questions, la réponse attendue, ce qui compte comme faux ou grave |
| `seances-A.json`, `seances-B.json` | Les messages envoyés à l'IA, les décisions et les notes que chacune rend fausses |
| `verdicts.csv` | Chaque réponse avec son verdict, la raison et, pour une faute grave, sa cause (`outil` ou `ia`) |
| `notes.csv` | Pour chaque décision et chaque note : corrigée, signalée, manquée, abîmée ou intacte de sens |
| `cout.csv` | Texte relu par conversation, si l'IA charge 15 000, 30 000 ou 60 000 tokens avant de commencer |
| `reponses/`, `consignes/`, `commandes/` | Réponses entières, règles et message reçus, commandes lancées avec la taille de leur sortie |

Les noms de conversation : `r` notes simples, `s` memo, `v` memoire, `p` version allégée ; projet `A` ou `B` ; `s` Sonnet, `h` Haiku ; numéro de 1 à 6. `-premier` marque une première tentative, refaite ensuite.

## Conditions écrites avant l'essai

Un outil vaut mieux que les notes simples si les quatre points sont vrais :

1. le haut de l'intervalle du texte relu est sous 1, pour les trois charges ;
2. le bas de l'intervalle de justesse est au-dessus de −10 points ;
3. décisions manquées : au plus celles des notes simples, plus 2 ;
4. aucune faute grave due à l'outil.

Un outil plus de 1,10 fois plus cher aux trois charges après la troisième conversation est arrêté. Le risque de 2,5 % de chaque côté est divisé par trois, car trois outils sont comparés à la même référence.

## Ce qui s'est mal passé

- Les règles du projet A provoquaient au départ 1 296 erreurs de contrôle avec `memoire`. C'est corrigé avant l'essai compté, pour les quatre méthodes.
- Une conversation où les commandes suivies ne correspondaient pas aux appels de l'IA était refaite une fois. `verdicts.csv` et `cout.csv` gardent les deux.
- Une note (`compta/charges-et-contrats.md`) a été retirée du compte avant l'essai : deux lecteurs ne la jugeaient pas rendue fausse.
- Les projets eux-mêmes ne sont pas ici : d'autres questions écrites dessus pourraient encore servir.
