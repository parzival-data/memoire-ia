# Six mémoires reliées

Projets fictifs. Ana torréfie du café (`torrefaction`), le vend en ligne (`boutique`), aide à la fête de son quartier ([`exemple`](../exemple/index/accueil.md)) et garde ce qu'elle sait du graphisme (`graphisme`). Le prix du paquet reste entre associés, dans un dépôt privé au-dessus de l'atelier et de la boutique (`gerance`). Son [arbre mère](arbre-mere/index/accueil.md) relie le tout.

Pour voir une alerte passer d'un projet à l'autre, remplace 7.80 par 8.90 dans `torrefaction/achats.csv` : le prix du paquet prévient que sa source a changé. Corrige ensuite la preuve et le résumé de `torrefaction/notes/cafe-vert.md` : il est alors à revérifier. À chaque étape :

```sh
cd arbre-mere
memoire chercher prix paquet --projets
```
