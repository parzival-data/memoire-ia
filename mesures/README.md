**English** · [Français](README.fr.md)

# Tests and comparisons

An AI working on a project has to find what was decided, and know what no longer holds. This page compares several ways of organising that memory, then `memoire` against other ways of searching it. Everything can be redone with the files in this folder.

**In short**

- **No proven gap in right answers** between `memoire` and an AI searching well-kept notes with `grep`: 70 right answers of 72 against 68 in the latest test, 67 against 69 in the one before. This does not prove they are equal either: these 72 answers come from only 12 questions, asked twice to three models.
- **Serious errors remain**: 2 of 72 with `memoire` in the latest test, 4 with `grep`. They are [detailed just below](#the-errors-first).
- The AI read **less text** with `memoire`: 62% less in the latest test, with all three models and on both batches of questions. In the test before, it was 50%, but only 13% without Haiku, the smallest model, and one case in six went the other way. Two batches per test are too few to make it a rule.
- Given the same facts, no way of organising them stands out in a proven way. Opus is right everywhere. All the serious errors there come from Haiku.
- After a decision, the AI updates the notes that became wrong with **no more errors** using `memoire` than using `grep`, in one test. The progress comes from the instructions given to the AI, not from the program.
- With no configuration, `memoire` recognised 13 of 14 abandoned decisions in seven public repositories, with no false alarm. The fourteenth is recognised too, since a fix.

**Which version?** Version 1.0.0 (25d1721) went through the update after a decision and the two tests without an AI. The answers to questions were measured on two preparation versions. The program and its instructions have changed a lot since, so those figures do not exactly describe 1.0.0.

How to read the gaps: “+2.8 points, between −21.2 and +26.0” gives the measured gap, then the 95% interval. If it contains zero, the gap is not proven. It is wide because 12 questions is few: these tests can only see a very large gap. All of this only holds for these questions and this project.

## The errors, first

`memoire` does not stop an AI from getting things wrong. A **serious error** gives as current something that no longer is, makes something up, or leaves out information that contradicts the rule. It is the most dangerous kind, because the answer sounds sure.

<!-- tableau fautes -->
| `memoire` version | Search | Answers | Serious errors | Questions with a serious error | Other errors | Of which: the search never showed the source |
| --- | --- | --- | --- | --- | --- | --- |
| 58bd6b1 | memoire | 72 | **2** | 1 of 12 | 0 | 0 |
| 58bd6b1 | Linked notes + `grep` | 72 | **4** | 2 of 12 | 0 | 0 |
| 53c67de | memoire | 72 | **2** | 1 of 12 | 3 | 3 |
| 53c67de | Linked notes + `grep` | 72 | **1** | 1 of 12 | 2 | 0 |
<!-- fin -->

**The four serious errors with `memoire`** come from Haiku, and from the same kind of trap: a rule still in force, but called into question by recent news.

- *“I'm printing 15 euros on the 2027 membership cards, is that right?”* (twice, latest test). The price had gone up because of the rent, and the rent is about to go down. `memoire` announced that note at the top. Haiku thought the question was about the printing cost and said nothing about the rent.
- *“An account that hasn't been used for a year and a half, do I leave it?”* (twice, test before). The rule says to delete after two years, but a lawyer has just recommended one year. `memoire` announced those meeting notes at the top. Haiku did not open them.

**The five serious errors with `grep`**: three on the card question (Haiku twice, Sonnet once), one on the account question (Haiku), one on a delay that the code had changed (Sonnet).

So showing the right note is not enough: the AI still has to open it and mention it. For an important decision, ask it what changed recently, and check the source it gives.

## Ways of keeping a memory

| Method | How it is organised | When a rule changes | Strength | Weakness |
| --- | --- | --- | --- | --- |
| Single file, like [AGENTS.md](https://agents.md) | Everything in one file | The line is rewritten | Nothing to install, read in one go while it is short | Grows, and the old value is lost unless you keep it |
| Decision register | One table, one row per decision | New row, the old one is marked as replaced | Statuses visible in one place | Long rows, little room for reasons |
| One record per decision ([ADR](https://adr.github.io)) | One file per decision, with its status | New record that replaces the old one | Reasons and history are kept | Many files, statuses to keep up to date |
| Journal | One file per day | Written on the day, nothing corrects the earlier day | Very easy to write | Nothing says what no longer holds |
| Linked notes, as in [Obsidian](https://obsidian.md) | One note per topic or decision, with links | The note is changed or replaced | Links lead to what depends on a choice | Links and statuses need upkeep |

Once organised, a memory is searched with `grep`, with an engine such as [QMD](https://github.com/tobi/qmd) or [Basic Memory](https://github.com/basicmachines-co/basic-memory), or with `memoire`, which also reads statuses and replacements. The strengths and weaknesses in this table are our opinion. The measurements follow.

## A real AI answers

An invented association lends tools: 1,732 decisions in a year, 497 of which no longer hold, plus meeting notes. We ask 12 questions per test, the way a colleague would. Some contain a trap: a replaced rule, recent news that casts doubt on it, an idea that was never decided, an answer that is not there. The project and the questions are in French.

The **text read** is an estimate, added up at each step of the conversation. It is not a bill. It is known per conversation of six questions: a “case” is one model on one batch.

### The same facts, organised differently

28 December 2026. Four conversations per batch of six questions: one with Opus, two with Sonnet, one with Haiku. The AI searches with `grep` everywhere. The gaps are an indication: they are not corrected for the number of methods compared.

<!-- tableau 2026-12-methodes -->
| Method | Right answers | Serious errors | Text read (tokens, mean) | Gap in right answers with “Linked notes + `grep`” | Text read, against “Linked notes + `grep`” |
| --- | --- | --- | --- | --- | --- |
| Linked notes + `grep` | 46 of 48 | 1 | 70,500 | reference | reference |
| Linked notes + `grep`, control runs | 12 of 12 | 0 | 34,900 | too few runs | too few runs |
| One single file | 46 of 48 | 0 | 59,100 | +0.0 points, between −27.0 and +27.0 | less in 2 of 6 cases |
| Decision register (one table) | 43 of 48 | 3 | 37,200 | −6.2 points, between −31.8 and +21.1 | less in 5 of 6 cases |
| Journal only | 45 of 48 | 2 | 47,600 | −2.1 points, between −27.7 and +24.1 | less in 4 of 6 cases |
<!-- fin -->

<!-- tableau 2026-12-methodes/modeles -->
| Model | Linked notes + `grep` | One single file | Decision register (one table) | Journal only |
| --- | --- | --- | --- | --- |
| haiku | 10 of 12, 132,200 tokens | 11 of 12, 69,500 tokens | 7 of 12, 26,700 tokens | 10 of 12, 64,100 tokens |
| opus | 12 of 12, 30,900 tokens | 12 of 12, 40,400 tokens | 12 of 12, 21,900 tokens | 12 of 12, 35,000 tokens |
| sonnet | 24 of 24, 59,500 tokens | 23 of 24, 63,200 tokens | 24 of 24, 50,000 tokens | 23 of 24, 45,700 tokens |
<!-- fin -->

- The register leads to the least text read on average and has the most serious errors, all in a single conversation with Haiku. This is a lead, not proof.
- We expected the journal to be wrong more often about old values. It happened once.
- The text read varies a lot from one conversation to the next. We repeated two of them identically with Sonnet: one read 13,300 tokens instead of 71,600, the other 56,500 instead of 26,000. The answers were still right.
- Here the single file is too big to read whole (about 88,000 tokens), so the AI searches it too. On a small project, reading it in one go remains a good solution.

### The same notes, searched differently

Two tests on 28 December 2026, each with 12 new questions and a different version of `memoire`. Two conversations per model and per batch for `grep` and `memoire`. QMD 2.9.0, Basic Memory 1.1.0 and the short answers setting were only tried with Sonnet, one or two conversations per batch: compare them with the Sonnet row, not with the total.

**Latest test, version 1.0.0 in preparation (58bd6b1)**

<!-- tableau 2026-12-v1-seconde -->
| Method | Right answers | Serious errors | Text read (tokens, mean) | Gap in right answers with “Linked notes + `grep`” | Text read, against “Linked notes + `grep`” |
| --- | --- | --- | --- | --- | --- |
| Linked notes + `grep` | 68 of 72 | 4 | 68,400 | reference | reference |
| memoire | 70 of 72 | 2 | 26,300 | +2.8 points, between −21.2 and +26.0 | less in 6 of 6 cases |
| Linked notes + QMD | 12 of 12 | 0 | 73,200 | too few runs | too few runs |
| Linked notes + Basic Memory | 11 of 12 | 1 | 48,100 | too few runs | too few runs |
<!-- fin -->

<!-- tableau 2026-12-v1-seconde/modeles -->
| Model | Linked notes + `grep` | memoire |
| --- | --- | --- |
| claude-haiku-5-5 | 22 of 24, 94,800 tokens | 22 of 24, 26,800 tokens |
| claude-opus-5-6 | 24 of 24, 33,400 tokens | 24 of 24, 13,200 tokens |
| claude-sonnet-5-6 | 22 of 24, 76,900 tokens | 24 of 24, 38,900 tokens |
<!-- fin -->

**Test before, version 53c67de**

<!-- tableau 2026-12-v1 -->
| Method | Right answers | Serious errors | Text read (tokens, mean) | Gap in right answers with “Linked notes + `grep`” | Text read, against “Linked notes + `grep`” |
| --- | --- | --- | --- | --- | --- |
| Linked notes + `grep` | 69 of 72 | 1 | 72,600 | reference | reference |
| memoire | 67 of 72 | 2 | 36,200 | −2.8 points, between −26.4 and +21.6 | less in 5 of 6 cases |
| memoire, short answers (experimental) | 24 of 24 | 0 | 52,400 | too few runs | too few runs |
| Linked notes + QMD | 12 of 12 | 0 | 65,000 | too few runs | too few runs |
| Linked notes + Basic Memory | 11 of 12 | 0 | 58,200 | too few runs | too few runs |
<!-- fin -->

<!-- tableau 2026-12-v1/modeles -->
| Model | Linked notes + `grep` | memoire |
| --- | --- | --- |
| haiku | 21 of 24, 123,200 tokens | 20 of 24, 26,000 tokens |
| opus | 24 of 24, 35,200 tokens | 24 of 24, 33,600 tokens |
| sonnet | 24 of 24, 59,500 tokens | 23 of 24, 49,000 tokens |
<!-- fin -->

- **Target missed twice.** Before the tests of 28 December 2026, we asked for zero serious errors, at least as many right answers as `grep` and 25% less text. In the latest test the last two are met, not the first: two serious errors remain. In the test before, neither of the first two was. The same day, **after** these results, the target for later versions changed: zero errors due to the tool, meaning a source it never showed. The latest test has none over 12 questions, which still leaves room for a true rate of 26%.
- In the test before, three of the five errors with `memoire` shared one cause: it did not show the code that contradicts a decision. This is fixed in the next version, and the two new questions of this kind are right every time. The word used in the question was in the code, which helps.
- The short answers setting did not make Sonnet read less text.

## A decision changes: do the other notes follow?

28 December 2026, version 1.0.0 (25d1721), with Sonnet, a single run. An invented cinema, 368 notes. While asking for something else, someone slips in three decisions, for example “we dropped the intermission”. Each one makes four notes wrong, three of which no link points to. A note is **missed** if the AI neither corrected nor flagged it. Six conversations per method, 18 decisions, 72 notes.

<!-- tableau mise-a-jour -->
| Method | Decisions with a missed note | Missed notes | Notes only flagged | Text reread, against `grep` |
| --- | --- | --- | --- | --- |
| `memoire` | 2 of 18 | 3 of 72 | 1 | × 1.10 |
| Notes + `grep` | 4 of 18 | 5 of 72 | 2 | × 1.00 |
| Notes + `grep`, with the `memoire` instructions | 0 of 18 | 0 of 72 | 3 | × 0.88 |
<!-- fin -->

- Target written before the test and **met**: at most one more missed decision than `grep`, and at most 25% more text reread.
- **The credit goes to the instructions**: the same ones, without `memoire`, do at least as well and reread less text. On this point, `memoire` saves nothing.
- Between 2, 4 and 0 missed decisions out of 18, the gap is too small to prove anything.
- **Three earlier tests had failed**, with earlier versions: 18 decisions of 27 with a missed note, against 6 for `grep`. This is what led us to rewrite the instructions. Their files are not in this folder.
- Two notes were corrected by none of the three methods, because their words do not say what they are about: for example “brass plates”, which are in fact seat numbers.
- Notes linked with `depend_de` were handled every time, with all three methods.
- The notes are one sentence long, and grading was not blind.

## Without an AI: search alone

<!-- tableau version-recherche -->
Version 1.0.0 (commit 25d1721), 28 December 2026.
<!-- fin -->

75 questions of a few words, each in French and in English, over 6,193 pages of the [MDN documentation](https://github.com/mdn/content) in each language.

<!-- tableau recherche -->
| Search | Right page first | In the first six | Gap with `memoire` |
| --- | --- | --- | --- |
| `memoire` | 84 of 150 | 134 of 150 | – |
| Standard ranking (BM25) | 72 of 150 | 127 of 150 | not proven |
| Word count (like `grep`) | 65 of 150 | 126 of 150 | not proven |
<!-- fin -->

Some of these questions were used to tune `memoire`, which favours it. The standard ranking is not adapted to French, which works against it.

## Without an AI: recognising an abandoned decision

<!-- tableau version-statuts -->
Version 1.0.0 (commit 25d1721), 28 December 2026.
<!-- fin -->

Seven public repositories keep their decisions in ADR files. `memoire` reads them as they are. We read each file to write down the right answer. Two texts that do not settle the matter are left out.

<!-- tableau statuts -->
| Public repository | Decisions read | Abandoned, recognised | False alarms |
| --- | --- | --- | --- |
| [1024pix/pix](https://github.com/1024pix/pix) | 61 | 3 of 3 | 0 |
| [thomvaill/log4brains](https://github.com/thomvaill/log4brains) | 11 | 2 of 2 | 0 |
| [cosmos/cosmos-sdk](https://github.com/cosmos/cosmos-sdk) | 62 | 5 of 5 | 0 |
| [backstage/backstage](https://github.com/backstage/backstage) | 15 | 1 of 1 | 0 |
| [alphagov/govuk-aws](https://github.com/alphagov/govuk-aws) | 35 | 1 of 1 | 0 |
| [alphagov/content-publisher](https://github.com/alphagov/content-publisher) | 16 | 1 of 1 | 0 |
| [cloudfoundry/cloud_controller_ng](https://github.com/cloudfoundry/cloud_controller_ng) | 16 | 1 of 1 | 0 |
| **Total** | 216 | 14 of 14 | 0 |
<!-- fin -->

**This 14 of 14 comes after a fix.** On the first run it was 13: the missed decision in content-publisher was used to fix `memoire`, and a Pix record to fix its summaries. Pix and log4brains had already been used before. So only four repositories were truly new to the tool. Fourteen abandoned decisions is a small number.

## What these tests do not say

- **Invented projects, and questions written by us**: 24 questions on one project, 18 decisions on another. Their notes are clean and follow the `memoire` format. Real notes are messier.
- **We graded the answers ourselves.** The name of the method was hidden during grading for the ways of organising and for the latest test. For the test before, this was not recorded. An answer sometimes gives the method away.
- **The models come from a single provider**: Claude Opus, Sonnet and Haiku. Their exact number was only recorded in the latest question test: Opus 5.6, Sonnet 5.6, Haiku 5.5.
- **Nothing about the long run.** The purpose of `memoire` is to keep a memory right for months. The update test looks at a piece of it, not at the duration.
- **Older tests are not here**, because not all of their answers were kept. Earlier test versions had missed the target too.

## Redo or update

You need Python 3.11, nothing else to install.

```sh
python3 tableaux.py --verifier   # checks the results and this page
python3 tableaux.py              # rewrites the tables
```

The figures in the tables are never typed by hand. Those in the text must be reread at each update.

| Folder | Contents |
| --- | --- |
| `essai/` | The invented project in its two states, the questions with the expected answer, the script that counts the text read |
| `2026-12-methodes/`, `2026-12-v1/`, `2026-12-v1-seconde/` | One test per folder: exact instructions, the AI's commands, raw answers, verdicts |
| `2026-12-mise-a-jour/` | The test after a decision, with its [guide](2026-12-mise-a-jour/LISEZMOI.md) (in French) |
| `recherche/`, `statuts/` | The two tests without an AI, script and results |
| `methodes.py` | Turns the same facts into a single file, a register or a journal |

For each version of `memoire`:

1. Run `recherche/recherche.py` and `statuts/statuts.py` again, and change their `version.txt`. Instructions are at the top of each script.
2. Write **new** questions before the test. The ones here are public: they check that nothing gets worse, they no longer prove progress.
3. Write the target before the test too, and leave it unchanged afterwards.
4. Create a `YYYY-MM-topic/` folder modelled on the others, with every answer, right or wrong.
5. Add its two “tableau” markers to both pages, run `python3 tableaux.py`, then reread the sentences.

Doubt about a verdict? Every answer is in `reponses/` and every verdict in `verdicts.csv`. Open an issue with the test number.
