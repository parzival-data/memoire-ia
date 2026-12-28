<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/banniere-sombre.png">
    <img src="docs/images/banniere-clair.png" width="100%" alt="memoire : des notes en Markdown que tes IA lisent, tiennent à jour et remettent en question.">
  </picture>
</p>

<p align="center">
  Ton IA ne relit plus tout le projet à chaque conversation : elle trouve la bonne note,<br>
  écrit ce qu'elle apprend et sait ce qui n'est peut-être plus vrai.
</p>

<p align="center">
  <b><a href="#installer">Installer</a></b> ·
  <a href="docs/guide.md">Guide</a> ·
  <a href="docs/relier-des-projets.md">Relier des projets</a> ·
  <a href="exemple/index/accueil.md">Exemple</a> ·
  <a href="https://github.com/parzival-data/memoire-ia/releases">Versions</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/demo-sombre.gif">
    <img src="docs/images/demo-clair.gif" width="90%" alt="Une recherche trouve la note inventaire. Le prix d'une tente change dans tarifs.csv. La même recherche avertit alors que la preuve est périmée, et memoire impact désigne le budget à relire.">
  </picture>
</p>

<p align="center"><sub>Les réponses du programme, abrégées, sur l'<a href="exemple/index/accueil.md">exemple</a> fourni.</sub></p>

## Pourquoi

- **Lire moins.** Quelques mots-clés mènent à la section utile, au lieu de tout le dossier.
- **Savoir ce qui ne tient plus.** Une note dit de quoi elle dépend et ce qui la prouve. Quand cela change, elle est signalée, et celles qui en dépendent aussi.
- **Ne pas ressortir une vieille décision.** Une décision remplacée quitte la recherche, mais reste dans le projet avec sa raison.
- **Garder la main.** L'IA propose les décisions et les règles, un humain les valide.
- **Rester chez toi.** Des fichiers Markdown dans ton dépôt Git, un petit programme, aucune base de données ni service en ligne.

Conçu pour Claude Code et Codex. Une IA sans terminal lit les mêmes notes, à partir d'un index prêt à parcourir.

## Installer

Une fois par machine, sans rien compiler. Sous Windows, dans PowerShell :

```powershell
irm https://raw.githubusercontent.com/parzival-data/memoire-ia/v0.5.2/installer.ps1 | iex
```

Sous Mac et Linux :

```sh
curl -fsSL https://raw.githubusercontent.com/parzival-data/memoire-ia/v0.5.2/installer.sh | sh
```

Puis dans chaque projet :

```sh
memoire installer mon-projet
cd mon-projet
memoire construire
memoire verifier
```

Aucun fichier existant n'est remplacé. Remplis ensuite `memoire.toml` et `ETAT.md`, ou demande-le à ton IA. Dans Codex, accepte une fois le contrôle automatique avec `/hooks`.

<details>
<summary>Compiler soi-même, ou changer de version</summary>

<br>

Les deux scripts vérifient la somme de contrôle du programme. Avec [Rust](https://rustup.rs) 1.89 ou plus, tu peux aussi compiler :

```sh
cargo install --locked --git https://github.com/parzival-data/memoire-ia --tag v0.5.2
```

Pour un projet qui a déjà une mémoire : [passer à une version plus récente](docs/guide.md#passer-un-projet-à-une-version-plus-récente).

</details>

## Une note

```markdown
---
type: decision
statut: valide
resume: On facture au mois, sans engagement.
depend_de: ["[[etude-des-prix]]"]
preuves: ["src/prix.py#total"]
---
# Facturation mensuelle

Texte libre, avec des liens [[autre-note]].
```

Si l'étude des prix ou la fonction `total` change, cette décision est signalée « à revérifier ». Seul `resume` est vraiment utile partout, et des notes Obsidian marchent sans conversion.

## Au quotidien

Tu parles à ton IA comme d'habitude. C'est elle qui lance les commandes :

| Moment | Commande |
| --- | --- |
| Trouver | `memoire chercher tentes euros` |
| Voir le statut et les liens d'une note | `memoire fiche budget` |
| Lire une seule section | `memoire lire <note>#<section>` |
| Savoir quoi relire après un changement | `memoire impact tarifs.csv` |
| Contrôler ce qui vient d'être écrit | `memoire fin`, automatique à chaque réponse |

**Ton projet a déjà ses habitudes ?** Garde-les. L'outil lit aussi un [registre en tableau](docs/guide.md#les-registres-en-tableau), un [journal de décisions en un seul fichier](docs/guide.md#un-journal-en-un-seul-fichier), un [dossier d'ADR](docs/guide.md#un-remplacement-écrit-dans-une-note) et [les mots du projet](docs/guide.md#garder-les-mots-du-projet). `memoire examiner` propose les réglages, sans rien écrire.

## Plusieurs projets

```mermaid
flowchart TD
    M["Arbre mère<br/>toi seul"]
    D["Direction<br/>les responsables"]
    E["Entreprise<br/>toute l'équipe"]
    G["Graphisme<br/>tes connaissances"]
    C["Cours<br/>ton groupe"]
    M --> D --> E
    M --> G
    M --> C
```

Chaque case est un dépôt Git, avec ses propres lecteurs. Un dépôt lit ceux d'en dessous, et ceux d'en dessous ignorent qu'il existe. Rien n'est recopié, et tu peux commencer par un seul projet. [Relier des projets](docs/relier-des-projets.md) montre comment faire.

## Essayer avec l'exemple

[`exemple/`](exemple/index/accueil.md) est une petite mémoire fictive, déjà remplie : une décision qui en remplace une autre, un budget qui dépend d'un inventaire, une preuve dans un fichier de prix, une contradiction ouverte et un tableau de questions. Essaie les commandes sans rien préparer :

```sh
memoire --racine exemple chercher tentes euros
memoire --racine exemple fiche budget
memoire --racine exemple liste --type question --statut ouvert
```

Change ensuite le prix d'une tente dans `exemple/tarifs.csv` et lance `memoire --racine exemple verifier` : la preuve de l'inventaire n'est plus vraie, et l'outil le dit.

## Ce qu'il ne fait pas

- Il cherche des mots, pas du sens : « TVA » ne trouve pas « taxes ». Quand le résultat est faible, il le dit et propose des sujets du projet pour reformuler.
- Il contrôle la cohérence, pas la vérité : une phrase fausse, sans preuve ni dépendance, passe inaperçue.
- Il est encore à l'essai. Dans une première comparaison, neuf questions sur une petite mémoire, l'IA a répondu aussi juste avec et sans lui, en lisant environ moitié moins.

La [liste complète des limites](docs/guide.md#limites-connues) est dans le guide.

## Pour une IA

Tu travailles dans un projet qui a cette mémoire ? Son `AGENTS.md` suffit, inutile de lire cette page. Tu modifies cet outil ? Lis [AGENTS.md](AGENTS.md).
