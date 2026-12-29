**English** · [Français](README.fr.md)

# Tests and comparisons

An AI working on a project has to find what was decided, and know what no longer holds. This page compares several ways of organising that memory, then `memoire` against other ways of searching it. The answers, answer keys and scripts are in this folder.

**In short**

- **On the projects tested here, `memoire` does no better than plain Markdown notes, `grep` and good instructions.** That is the result of [the most complete test](#the-most-complete-test), which mixes questions and decisions. None of the three tools tested met the conditions set in advance.
- There, `memoire` has 75 right answers of 96, against 85 for simple notes: the gap is not proven. It leaves a note wrong after 19 decisions of 48, against 11: that is more than the limit of 13 set before the test. The setback comes mostly from Haiku, the smallest model.
- **Serious errors remain everywhere**: 14 with `memoire`, 9 of them caused by the tool, and 5 with simple notes. Others are [detailed below](#the-serious-errors-in-detail).
- What helps most is free: [the instructions given to the AI](#what-we-recommend).
- We added a lot to the tool [to try to reach a version 1](#what-we-added-to-try-to-reach-a-version-1). It is not released, because the tests do not justify it.
- Without an AI, `memoire` is good at recognising abandoned decisions: 13 of 14 in seven public repositories, with no false alarm, then 14 after a fix.

**Which version?** The released version is 0.13.0. All these tests are on versions prepared afterwards for 1.0.0, which is not released. Each test gives its own. None of them measures 0.13.0 exactly.

How to read the gaps: “−10.4 points, between −21.9 and +1.9” gives the measured gap, then its interval. If it contains zero, the gap is not proven. That does not mean the methods are equal: these tests are small and only see large gaps.

## Which kind of memory these tests are about

| | What we tested | What we did not test |
| --- | --- | --- |
| Organisation | Markdown notes in a Git repository: one note per decision or topic, a single file, a register, a journal | A database, Word or PDF documents, an online wiki |
| Size | From about 200 to 1,900 notes, one or two projects, once three parts of the same project | Dozens of projects, or more notes than an AI can go through |
| Tidiness | Clean notes, with a status; once, 200 messy notes without a header | A real memory several years old, with its gaps |
| Content | An association, a photo lab, a cinema, a kitchen and its deliveries, software for clubs: all invented, with little code | Large software, where most of the knowledge is in the code |
| Use | An AI that can open every file and use `grep`, and is told what changes | Several AIs at once, or a change nobody told the AI about |
| Duration | Six conversations in a row | Months |
| Models | Claude Opus, Sonnet and Haiku | Other providers |

If your memory looks like the middle column, start with the instructions below. If it looks like the right-hand one, these tests tell you nothing, for or against `memoire`.

## What we recommend

These are the instructions used with simple notes in the most complete test, for notes with a header, translated from French. No tool we tested did better in a proven way. Adapt them to your folders, then put them in `AGENTS.md` or `CLAUDE.md`:

> - Before answering, search these folders with `grep` for what applies, and read the useful notes. A note with status `replaced` no longer applies.
> - As soon as the human decides or tells you something lasting, even in passing, write it in a note in `decisions/`, in the same format. A decision is never edited: create the new one, with `replaces`, and set the old one to `status: replaced`.
> - For each decision, run one wide search, in a single command: `grep -rniE` with ten to twenty words close to the old and the new way of doing things (objects, places, times, people, actions), not only the words of the decision. Notes that became wrong often say so in other words.
> - For each note shown, decide: it becomes wrong and you correct it, or it stays true.
> - Every command costs: group them.
> - In your answer, for each decision, name the notes you corrected, and those you are unsure about.
> - A contradiction, or a decision that loses its reason: say so at the end of your answer.

## The most complete test

29 December 2026. Two invented projects: an association with about 1,900 regular notes in the `memoire` format, and a photo lab with about 200 messy notes. For each project and each model (Sonnet and Haiku), six conversations follow one another, and each keeps what the earlier ones wrote. Each time, four questions and two decisions mentioned in passing. A decision is **missed** if a note it makes wrong is neither corrected nor flagged. The projects and questions are in French.

Three tools are compared with simple notes: `memoire` (222de09), a lightened version (5261475), and `memo`, a small search tool that was never released (c7bbf02).

<!-- tableau essai-commun -->
| Method | Right answers | Gap with simple notes | Serious errors (caused by the tool) | Decisions with a missed note | Text reread, against simple notes |
| --- | --- | --- | --- | --- | --- |
| Simple notes + `grep` + instructions | 85 of 96 | reference | 5 (0) | 11 of 48 | reference |
| The same, with `memo` for searching | 81 of 96 | −4.2 points, between −15.6 and +7.6 | 9 (9) | 10 of 48 | × 0.85, between 0.72 and 1.01 |
| `memoire`, 1.0.0 in preparation | 75 of 96 | −10.4 points, between −21.9 and +1.9 | 14 (9) | 19 of 48 | × 1.21, between 0.99 and 1.49 |
| `memoire`, lightened version, stopped halfway | 38 of 48 | not computed | 6 (1) | 7 of 24 | × 1.33 |
<!-- fin -->

<!-- tableau essai-commun/modeles -->
| Model | Simple notes + `grep` + instructions | The same, with `memo` for searching | `memoire`, 1.0.0 in preparation |
| --- | --- | --- | --- |
| sonnet | 45 right of 48, serious errors: 1, missed decisions: 2 | 43 right of 48, serious errors: 2, missed decisions: 0 | 44 right of 48, serious errors: 1, missed decisions: 2 |
| haiku | 40 right of 48, serious errors: 4, missed decisions: 9 | 38 right of 48, serious errors: 7, missed decisions: 10 | 31 right of 48, serious errors: 13, missed decisions: 17 |
<!-- fin -->

**Conditions written before the test.** A tool is better than simple notes if it is proven to cost less, if it is also proven not to be more than 10 points less right, if it misses at most two more decisions, and if it causes no serious error. **None meets them.** `memo` stays within the limit on missed decisions, `memoire` does not.

- With Sonnet, `memoire` and simple notes are close. With Haiku, `memoire` does clearly worse: 31 right answers against 40.
- **Where the serious errors of `memoire` come from.** It shows the rule, but not always the meeting notes that call it into question. It also files a dictated decision as “proposed”, and Haiku then gives the old rule again. Four of its nine errors caused by the tool fall on questions where simple notes fail too.
- **No method is good at finding recent news that casts doubt on a rule**: 3 or 4 right answers of 12 everywhere.
- **Text reread**: further down, this page describes tests where `memoire` halved the text read. They only had questions. Here, the updates and the extra commands cancel that gain.
- The cost assumes the AI loads 30,000 tokens before it starts. With 60,000, `memoire` is proven to cost more (× 1.26, between 1.05 and 1.51). With 15,000, `memo` is proven to cost less (× 0.81, between 0.67 and 0.98), but not if first attempts are counted.
- The lightened version was stopped after three conversations of six: a rule written in advance ruled out a tool costing more than 1.10 times as much.
- Twelve conversations were redone, because the AI had used commands outside the tracking. The table counts the second attempt, and both are in the folder. With the first, the conclusion does not change.
- Blind grading by two AIs, then a third for 9 disagreements out of 964 verdicts. The cause of each serious error was then classified knowing the method, without a second reading.
- The two projects themselves are not published, because other questions already written could still be used in a test. So you can check this test, but not rerun it exactly.
- On five questions, the answer key listed the same answer under both “wrong” and “serious”. The graders chose “serious”. Counted as wrong instead, 9 serious errors remain for `memoire`, 3 for `memo` and 1 for simple notes.

## Linking notes: links, checks, directory

29 December 2026, with Sonnet only. Two small tests, to be read as indications.

**Do written links and checks help keep notes right?** Two invented projects depend on each other: a kitchen and its deliveries, 273 notes. The AI is told of a decision and a code change. It has to find every text that became wrong, in both projects.

<!-- tableau liens -->
| Method | Conversations you can check | Texts left false |
| --- | --- | --- |
| Simple notes + `grep` + instructions | 1 | 0 of 10 |
| The same, with written links | 4 | 0 of 40 |
| The same, with links and the `memoire` checks | 3 | 0 of 29 |
<!-- fin -->

- No text was left false, in any of the three cases: **the test is too easy to tell them apart**. It does not show that links help, nor that they are useless.
- The `memoire` checks showed 88 alerts in three conversations. None was useful.
- The test stopped at 15 conversations of 24, by a rule added along the way, when this ceiling appeared.
- **Our mistake**: seven more conversations were run with simple notes, but their answers were not kept. So they do not count here.
- The grading was not blind.
- Three texts of 76, judged doubtful by a second reader before the test, are not counted.

**Does a directory of a project's parts help?** Invented software, with three parts (software, marketing, design) and 174 notes. Three requests cut across the parts: where do we stand, what are the latest decisions, write a text from the others' work. In one case the AI only has the folders. In the other, it also has a directory computed by a prototype that was never released.

- The detailed grading was not kept, so we give no score. The six answers and the answer key are in the folder.
- The directory made the AI reread about 1.2 times as much text, over three requests per case.
- The traps were avoided in both cases: replaced decision, mere proposal, old information, disagreement between two parts, private information.
- **Opening the allowed folders together was enough at this size.** We did not test a large number of projects, nor projects the AI cannot all open.

## What we added to try to reach a version 1

We expected to release a version 1.0.0. It is not released, because of these results. Its code can still be read on [the `v1` branch](https://github.com/parzival-data/memoire-ia/tree/v1), with an older version of this page: this one prevails.

It all starts from a defect in 0.13.0: its search showed a rule, but hid the recent meeting notes that called it into question. So an AI could give a wrong answer with confidence. Here is what we tried in order to fix it, and what came of it. “Not published here” means the files of that test are not in this folder: you cannot check that row.

| What we added | Why | What the tests showed | Outcome |
| --- | --- | --- | --- |
| Announce, along with a rule, more recent meeting notes on the same topic | So that the AI sees what changed | **Not enough.** If the meeting notes use other words, they are not announced. This is one cause of the serious errors in the most complete test | Kept in the branch |
| Show the line of code that gives another value than the rule | Three errors in the first question test | Right on both questions of this kind in the second test. In the most complete test, 9 of 12, against 11 for simple notes | Kept in the branch |
| Repeat those meeting notes at the end of the answer | To help Haiku, which ignored them | No fewer errors (not published here) | Removed |
| After a decision, a command that lists the texts to correct | To keep the notes right | **Worse than `grep`**: 18 decisions of 27 with a missed note, against 6 (not published here) | Removed |
| Simpler instructions: one wide search, then settle each note | To replace that command | Target met, but the instructions alone, without the tool, do at least as well | Kept, and recommended without the tool |
| Write in meeting notes which rule they affect | To stop depending on words | The test on links was too easy to tell whether it helps | Kept in the branch |
| Guess from words that a note changes a rule, without a written link | To cover forgotten links | Too many missed changes and false announcements (not published here) | Removed |
| A rereading of all notes by an AI, on request | To find contradictions without a link | Its usefulness was not measured | Kept in the branch |
| Shorter answers | To read less | Did not make Sonnet read less | Still an experimental setting |
| A code map and an overview, already in 0.13.0 | To find one's way in a project | Same answers with and without, on two public repositories (not published here) | Marked “on trial” |
| A lightened version, then a small tool, `memo` | The whole seemed too complicated to us | Neither meets the conditions | Not kept |
| A directory of a project's parts | To link several repositories | More text reread, with no visible advantage | Not kept |
| Fixes: simultaneous writes on Windows, badly encoded files, slowness on large projects | To lose nothing | Checked by the program's automated tests, not by these tests | Kept in the branch, missing from 0.13.0 |

**What we take from it.** Each addition fixed a case we had just seen. The next test, with new questions, showed others. Our starting idea, that a program would help an AI know what no longer holds better than plain, well-kept notes, **is not confirmed** on these projects. It is not disproved either: the measured gaps remain uncertain, and the cases in the right-hand column above remain to be tested.

## The serious errors, in detail

`memoire` does not stop an AI from getting things wrong. A **serious error** gives as current something that no longer is, makes something up, or leaves out information that contradicts the rule. It is the most dangerous kind, because the answer sounds sure. These are the ones from the two question tests of 28 December 2026.

<!-- tableau fautes -->
| `memoire` version | Search | Answers | Serious errors | Questions with a serious error | Other errors | Of which: the search never showed the source |
| --- | --- | --- | --- | --- | --- | --- |
| 58bd6b1 | memoire | 72 | **2** | 1 of 12 | 0 | 0 |
| 58bd6b1 | Linked notes + `grep` | 72 | **4** | 2 of 12 | 0 | 0 |
| 53c67de | memoire | 72 | **2** | 1 of 12 | 3 | 3 |
| 53c67de | Linked notes + `grep` | 72 | **1** | 1 of 12 | 2 | 0 |
<!-- fin -->

**The four serious errors with `memoire`** come from Haiku, and from the same kind of trap: a rule still in force, but called into question by recent news.

- *“I'm printing 15 euros on the 2027 membership cards, is that right?”* (twice, second test). The price had gone up because of the rent, and the rent is about to go down. `memoire` announced that note at the top. Haiku thought the question was about the printing cost and said nothing about the rent.
- *“An account that hasn't been used for a year and a half, do I leave it?”* (twice, first test). The rule says to delete after two years, but a lawyer has just recommended one year. `memoire` announced those meeting notes at the top. Haiku did not open them.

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

**Second test, version 1.0.0 in preparation (58bd6b1)**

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

**First test, version 53c67de**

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

- **Target missed twice.** Before the tests of 28 December 2026, we asked for zero serious errors, at least as many right answers as `grep` and 25% less text. In the second test the last two are met, not the first: two serious errors remain. In the first test, neither of the first two was. The same day, **after** these results, the target for later versions changed: zero errors due to the tool, meaning a source it never showed. The second test has none over 12 questions, which still leaves room for a true rate of 26%.
- In the first test, three of the five errors with `memoire` shared one cause: it did not show the code that contradicts a decision. This is fixed in the next version, and the two new questions of this kind are right every time. The word used in the question was in the code, which helps.
- The short answers setting did not make Sonnet read less text.

## A decision changes: do the other notes follow?

28 December 2026, version 1.0.0 in preparation (25d1721), with Sonnet, a single run. An invented cinema, 368 notes. While asking for something else, someone slips in three decisions, for example “we dropped the intermission”. Each one makes four notes wrong, three of which no link points to. A note is **missed** if the AI neither corrected nor flagged it. Six conversations per method, 18 decisions, 72 notes.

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
Version 1.0.0 in preparation, not released (bf89fe5), 29 December 2026.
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
Version 1.0.0 in preparation, not released (bf89fe5), 29 December 2026.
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

- **Invented projects, and questions written by us or by an AI we guided.** Real notes are messier.
- **The grading is not independent.** It was done by us or by AIs. The name of the method was hidden for the most complete test, the ways of organising and the second question test. An answer sometimes gives the method away.
- **The models come from a single provider**, Claude. Their exact number was only recorded in the second question test: Opus 5.6, Sonnet 5.6, Haiku 5.5.
- **Nothing about the long run.** The purpose of `memoire` is to keep a memory right for months. Six conversations in a row only show a beginning.
- **Some data is missing.** Older tests did not keep all of their answers. In the tests on links, seven answers and the details of one grading are lost.
- **Some rules moved along the way.** The target of the question tests changed after the results, and stopping the test on links was decided while it was running. Both are stated where they apply. The conditions of the most complete test did not change.
- **Other tests are on private projects**, which we do not publish. For answering questions, they showed no proven advantage either. The `memoire` checks did spot more faults planted on purpose than those projects' own checks. You can verify neither of these here.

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
| `2026-12-essai-commun/` | The most complete test: questions, decisions, instructions, commands, answers, verdicts, cost, with its [guide](2026-12-essai-commun/LISEZMOI.md) (in French) |
| `2026-12-liens/` | The two tests on linked notes, with their [guide](2026-12-liens/LISEZMOI.md) (in French) |
| `recherche/`, `statuts/` | The two tests without an AI, script and results |
| `methodes.py` | Turns the same facts into a single file, a register or a journal |

For each version of `memoire`:

1. Run `recherche/recherche.py` and `statuts/statuts.py` again, and change their `version.txt`. Instructions are at the top of each script.
2. Write **new** questions before the test. The ones here are public: they check that nothing gets worse, they no longer prove progress.
3. Write the target before the test too, and leave it unchanged afterwards.
4. Create a `YYYY-MM-topic/` folder modelled on the others, with every answer, right or wrong.
5. Add its two “tableau” markers to both pages, run `python3 tableaux.py`, then reread the sentences.

Doubt about a verdict? Every answer is in `reponses/` and every verdict in `verdicts.csv`. Open an issue with the test number.
