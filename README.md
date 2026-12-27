# 🦀 Rust in 3 Hours

A hands-on, test-driven Rust course for **experienced developers**. You get 15 dense lessons (13 core + capstone + mastery roadmap), 44 exercises you solve in your own editor, instant feedback, and a capstone where you build an interpreter. Afterwards, a roadmap takes you from "productive" to "expert".

The course runner is itself a Rust program that uses **only the standard library**, so there's nothing to download and it works offline.

## Quick start

```bash
# Prerequisite: Rust ≥ 1.85 (edition 2024). Install from https://rustup.rs
cd rust_in_3_hours

cargo run                 # starts the web app → open http://localhost:7878
cargo run -- watch        # (second terminal) re-checks your current exercise on every save
```

Then open the project in an editor with **rust-analyzer** and follow the lessons.

> Tip: snapshot the pristine exercises first with `git init && git add -A && git commit -m start`.
> Later you can reset any exercise with `git checkout -- exercises/<module>/<file>.rs`.

## How it works

```
lessons/NN_topic.md        → lesson text, examples, quizzes (rendered in the web app)
exercises/NN_topic/*.rs    → YOU edit these until their tests pass
exercises/NN_topic/hints.txt
solutions/NN_topic/*.rs    → reference solutions (peek only when stuck!)
src/                       → the `rustcamp` runner (CLI + web server, std only)
web/                       → the single-page web app
```

Each exercise is a standalone file with `#[cfg(test)]` tests. The runner compiles it with
`rustc --test` and runs the tests. **Green tests mean done.**

## Commands

| Command | What it does |
|---|---|
| `cargo run` | Web app at http://localhost:7878 (lessons, quizzes, progress, Check/Hint/Solution buttons) |
| `cargo run -- watch` | Terminal mode: shows the first unfinished exercise and re-checks on save. Type `h`+Enter for a hint, `l` for the list, `q` to quit |
| `cargo run -- verify [filter]` | Check exercises in order and stop at the first failure |
| `cargo run -- run <name>` | Check one exercise, e.g. `cargo run -- run ownership2` |
| `cargo run -- hint <name>` | Show a hint |
| `cargo run -- list [filter]` | Pass/fail table for every exercise |
| `cargo run -- solution <name>` | Print the reference solution |
| `cargo run -- serve --port 8080` | Web app on another port |

`filter` is an exercise name or any part of a module name: `verify 07`, `list traits`.

Every exercise is also registered as a Cargo test target, so `cargo test --test basics1` works and
rust-analyzer understands each file. (Plain `cargo test` builds *all* exercises, which fails until you've solved them all. That's expected.)

## Curriculum (~3 hours core)

| # | Lesson | Minutes |
|---|---|---|
| 00 | Start here: workflow, tooling, the Rust mental model | 8 |
| 01 | Basics: syntax, types, expressions, control flow | 12 |
| 02 | Ownership: moves, copies & drops | 15 |
| 03 | Borrowing: references, slices & the aliasing rule | 15 |
| 04 | Structs, enums & pattern matching | 15 |
| 05 | Error handling: `Result`, `Option`, `?` | 12 |
| 06 | Collections & strings | 12 |
| 07 | Traits & generics | 18 |
| 08 | Closures & iterators | 15 |
| 09 | Lifetimes | 12 |
| 10 | Smart pointers & interior mutability | 12 |
| 11 | Fearless concurrency (+ async primer) | 15 |
| 12 | Advanced: macros, modules, unsafe, type-state | 14 |
| 13 | **Capstone**: build an interpreter (bonus) | 30 |
| 14 | Mastery roadmap | 5 |

Exercises marked ★ are expert-level stretch goals.

## Self-test (for course maintainers)

```bash
cargo run -- verify --dir solutions   # every reference solution must pass
cargo run -- list                     # every untouched exercise must fail
cargo run -- gen-manifest             # re-register exercises as Cargo test targets
```

See [docs/AUTHORING.md](docs/AUTHORING.md) to add your own lessons and exercises.
