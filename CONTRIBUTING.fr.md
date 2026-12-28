# Contribuer

<p><a href="CONTRIBUTING.md">English</a> · <b>Français</b></p>

Tickets et demandes de fusion sont bienvenus en français ou en anglais. Le code, ses commentaires et le guide sont en français ; les messages affichés par l'outil existent dans les deux langues.

## Par où commencer

| Tu veux | Fais ceci |
| --- | --- |
| Signaler un bug | [Ouvre un signalement](https://github.com/parzival-data/memoire-ia/issues/new?template=bug.yml) |
| Corriger une faute ou un petit bug | Ouvre directement la demande de fusion |
| Montrer des notes que l'outil lit mal | [Envoie un petit exemple inventé](https://github.com/parzival-data/memoire-ia/issues/new?template=format.yml). Pas besoin de Rust, et il devient un test |
| Ajouter une commande, un réglage ou un champ | Ouvre d'abord un ticket, et attends une réponse avant de coder |
| Signaler un problème de sécurité | N'ouvre pas de ticket. Voir [SECURITY.md](SECURITY.md) |

**N'envoie jamais rien d'un vrai projet** : ni nom, ni chemin, ni note, ni code. Réécris le cas avec un contenu inventé.

## Ce qui est accepté

- Un réglage doit servir à au moins deux sortes de projets.
- Les notes écrites par une version plus ancienne restent valides. `tests/projet-0.5.0/` le contrôle : corrige le programme, pas ce dossier.
- Tout reste en Markdown et dans Git. Ni base de données, ni service en ligne.
- Une dépendance de plus se justifie. Il y en a quatre aujourd'hui.

## Faire un changement

Il faut Git et [Rust](https://rustup.rs) 1.89 ou plus.

```sh
git clone https://github.com/parzival-data/memoire-ia
cd memoire-ia
cargo test
cargo run -- --racine exemple chercher budget
```

1. Pars de `main`, un sujet par demande de fusion. Moins de 400 lignes, c'est mieux.
2. Pour un bug, ajoute un test qui échoue sans ta correction.
3. Un texte affiché par l'outil s'écrit dans les deux langues, avec `t!` ou `f!`.
4. Si une réponse attendue change exprès, lance `MEMOIRE_ENREGISTRER=1 cargo test --test scenarios`, puis relis chaque ligne du diff.
5. **Ne lance pas `cargo fmt` sur le projet.** Le code ne le suit pas encore, et ton changement serait noyé. Désactive la mise en forme automatique de ton éditeur.
6. Ouvre la demande de fusion. Les tests tournent sous Windows, Mac et Linux.

[AGENTS.md](AGENTS.md) décrit chaque fichier source. Il s'adresse aux IA, mais sert aussi aux personnes.

## Avec une IA

Tu peux. Tu réponds du résultat : relis chaque ligne, et sache l'expliquer. Les grandes réécritures que personne n'a demandées sont fermées. Ne cite ni l'outil ni le modèle dans le code et les messages de commit.

## Relecture et versions

Une seule personne tient ce projet, une réponse peut donc prendre du temps. Elle relit, fusionne et publie. Les numéros suivent le [versionnage sémantique](https://semver.org/lang/fr/), et les utilisateurs lisent les changements dans [CHANGELOG.md](CHANGELOG.md) : ajoute une ligne si le tien se voit.

On discute du travail, pas de la personne. Insultes et harcèlement excluent du projet.

## Licence de ta contribution

Tu gardes tes droits d'auteur. En ouvrant une demande de fusion :

- tu confirmes avoir le droit de donner ce travail ;
- tu le publies sous [AGPL 3](LICENSE), comme le reste de l'outil. Dans `modele/` et `arbre-mere/`, c'est sous [CC0](https://creativecommons.org/publicdomain/zero/1.0/deed.fr) ;
- tu autorises aussi Timo Nogier à le diffuser sous d'autres licences, y compris commerciales, en plus de l'AGPL et jamais à sa place.

En échange, Timo Nogier s'engage à garder l'outil public sous AGPL 3, versions futures comprises, avec ta contribution si elle est acceptée. Une autre licence accordée à quelqu'un ne retire rien à personne : tout le monde, contributeur ou non, peut utiliser l'outil gratuitement selon l'AGPL.
