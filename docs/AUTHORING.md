# Authoring guide

Everything in the course is discovered from the filesystem. There is no central
registry, so adding a module means adding files.

```
lessons/NN_topic.md                  ← lesson shown in the web app
exercises/NN_topic/<name>.rs         ← exercise the learner edits
exercises/NN_topic/hints.txt         ← hints for that module's exercises
solutions/NN_topic/<name>.rs         ← reference solution (same file name)
```

The lesson id (`NN_topic`, the file stem) **must equal** the exercise directory
name. That is how the web app attaches exercises to a lesson. Sorting is natural
(`basics2` < `basics10`).

## Lesson markdown (`lessons/NN_topic.md`)

First lines:

```markdown
<!-- minutes: 15 -->
# Ownership: the one idea that makes Rust Rust
```

Supported syntax (a deliberately small renderer, see `web/markdown.js`):

* `#`, `##`, `###` headings. Every `##` shows up in the "On this page" sidebar.
* Paragraphs, **bold**, *italic*, `inline code`, [links](https://doc.rust-lang.org).
* Bulleted / numbered lists, **one level only** (no nesting, no code fences inside items).
* Tables with a `|---|` separator row. Escape pipes in cells as `\|`.
* Fenced code blocks with a language (`rust`, `bash`, `toml`, `text`). Rust blocks
  containing `fn main()` get a "▶ Playground" button, so make those compile.
* Callouts: a blockquote whose first line is `[!KIND]` (optionally followed by a custom title):
  `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`, `EXPERT`, `COMPARE`, `TRY`.
* `---` horizontal rule.
* Quizzes:

  ````
  ```quiz
  ? Question text (inline markdown allowed)
  - wrong option
  + correct option
  - wrong option
  > Explanation shown after answering.

  ? Next question…
  ```
  ````

## Exercise files (`exercises/NN_topic/<name>.rs`)

* Names are globally unique, lowercase, `[a-z0-9_]`, and end in a number: `ownership1`.
* Compiled with `rustc --edition 2024 --test`. No `main` needed, no external crates.
* The first line must be `//! # <name> — <Short title>` (em dash). The title appears in the UI.
* Follow with `//!` doc lines that explain the task. These are the learner's instructions.
* An exercise **must fail** in its initial state (via `todo!()`, a compile error to fix,
  or a wrong implementation), and **must pass** once solved. Tests define "solved".
* Keep tests deterministic and fast (well under 1 second; the runner times out at 20 s).
* Mark expert-level stretch exercises with `★` in the title.

## Hints (`exercises/NN_topic/hints.txt`)

```
=== ownership1
Markdown hint text. Can span
multiple lines.

=== ownership2
…
```

## Verifying your work

```bash
cargo run -- verify 05                 # learner view: first should fail
cargo run -- verify --dir solutions 05 # every solution must pass
cargo run -- gen-manifest              # register exercises for IDE support
```
