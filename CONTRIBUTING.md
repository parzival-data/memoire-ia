# Contributing

<p><b>English</b> · <a href="CONTRIBUTING.fr.md">Français</a></p>

Issues and pull requests are welcome in English or French. The code, its comments and the guide are in French; the messages the tool prints exist in both languages.

## Where to start

| You want to | Do this |
| --- | --- |
| Report a bug | [Open a bug report](https://github.com/parzival-data/memoire-ia/issues/new?template=bug.yml) |
| Fix a typo or a small bug | Open the pull request directly |
| Have notes the tool reads badly | [Send a small invented example](https://github.com/parzival-data/memoire-ia/issues/new?template=format.yml). No Rust needed, and it becomes a test |
| Add a command, a setting or a field | Open an issue first, and wait for an answer before you write code |
| Report a security problem | Do not open an issue. See [SECURITY.md](SECURITY.md) |

**Never send anything from a real project**: no name, path, note or code. Rewrite the case with invented content.

## What gets accepted

- A setting must help at least two different kinds of project.
- Notes written by an older version must stay valid. `tests/projet-0.5.0/` checks this: fix the program, not that folder.
- Everything stays in Markdown and Git. No database, no online service.
- A new dependency needs a reason. There are four today.

## Make a change

You need Git and [Rust](https://rustup.rs) 1.89 or later.

```sh
git clone https://github.com/parzival-data/memoire-ia
cd memoire-ia
cargo test
cargo run -- --racine exemple chercher budget
```

1. Branch from `main`, one subject per pull request. Under 400 lines is best.
2. For a bug, add a test that fails without your fix.
3. Text the tool prints goes in both languages, with `t!` or `f!`.
4. If an expected answer changes on purpose, run `MEMOIRE_ENREGISTRER=1 cargo test --test scenarios`, then read every line of the diff.
5. **Do not run `cargo fmt` on the project.** The code does not follow it yet, and your change would be lost in the noise. Turn off format on save.
6. Open the pull request. Tests run on Windows, Mac and Linux.

[AGENTS.md](AGENTS.md) describes each source file. It is in French and is meant for AI assistants, but it helps people too.

## Using an AI

You may. You answer for the result: read every line, and be able to explain it. Large rewrites nobody asked for are closed. Leave the name of the tool or model out of code and commit messages.

## Review and releases

One person maintains this project, so an answer can take time. The maintainer reviews, merges and publishes. Versions follow [semantic versioning](https://semver.org), and users see changes in [CHANGELOG.md](CHANGELOG.md): add a line there if yours is visible.

Discuss the work, not the person. Insults and harassment get you removed from the project.

## License of your contribution

You keep the copyright on your work. By opening a pull request:

- you confirm that you have the right to give this work;
- you publish it under the [AGPL 3](LICENSE), like the rest of the tool. In `modele/` and `arbre-mere/`, it is [CC0](https://creativecommons.org/publicdomain/zero/1.0/) instead;
- you also allow Timo Nogier to release it under other licenses, including commercial ones, in addition to the AGPL and never in its place.

In return, Timo Nogier commits to keeping the public tool under the AGPL 3, future versions included, with your contribution if it is accepted. A different license granted to someone takes nothing away from anyone: everybody, contributor or not, can use the tool for free under the AGPL.
