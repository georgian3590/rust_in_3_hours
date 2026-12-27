<!-- minutes: 5 -->
# Mastery roadmap: from 3 hours to expert

Three hours gives you the mental model, the core idioms, and the confidence to fight the borrow checker and win. Turning that into effortless fluency comes from building real things and reading great Rust code. Use this page as your map for the next 90 days.

## Expert self-assessment checklist

* Can design APIs that make invalid states unrepresentable (enums, newtypes, type-state).
* Knows when to borrow (`&str`, `&[T]`, `Cow`) vs when to simply own (`String`, `Vec<T>`).
* Writes iterator pipelines without sacrificing readability or allocating unnecessarily.
* Designs ergonomic error hierarchies with `thiserror` (libraries) and `anyhow` (apps).
* Picks static dispatch (`impl Trait` / generics) vs dynamic dispatch (`dyn Trait`) deliberately.
* Explains `Send` and `Sync` and chooses between threads, channels, atomics, and async.
* Writes minimal `unsafe` with clear `// SAFETY:` invariants and verifies it with Miri.
* Profiles before optimizing (`criterion` + flamegraphs) and knows memory layout / cache effects.

## A 30 / 60 / 90-day plan

| Horizon | Focus | Weekly habit |
|---|---|---|
| **Days 1–30** | Fluency & idioms | Solve 3–4 small problems/week (Exercism or AoC). Run `cargo clippy -- -W clippy::pedantic` and read every suggestion. |
| **Days 31–60** | Real-world crates & async | Ship one CLI tool and one HTTP service (`axum` + `sqlx` or `reqwest`). Add structured logging (`tracing`) and integration tests. |
| **Days 61–90** | Internals & performance | Read stdlib source and a popular crate. Profile a hot loop with `criterion`, write a small `unsafe` wrapper verified with Miri, or contribute a PR to an OSS crate. |

## Essential reading list

* **[The Rust Programming Language](https://doc.rust-lang.org/book/)** — the definitive free reference. Read chapters on lifetimes, traits, smart pointers, and async once more now that you have context.
* **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)** — quick, runnable refresher snippets.
* **[Rust for Rustaceans](https://nostarch.com/rust-rustaceans)** by Jon Gjengset — the best bridge from "it compiles" to expert idiomatic design.
* **[Rust Atomics and Locks](https://marabos.nl/atomics/)** by Mara Bos (free online) — the gold standard for concurrency, memory ordering, and building `Mutex`/`Arc` from scratch.
* **[The Rustonomicon](https://doc.rust-lang.org/nomicon/)** — the dark arts of `unsafe`, variance, aliasing, and FFI.
* **[Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/)** — how futures, `Waker`, `Pin`, and executors actually work.
* **[Zero To Production In Rust](https://www.zero2prod.com/)** by Luca Palmieri — backend engineering, observability, testing, and deployment in Rust.
* **[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)** — how great Rust libraries feel to use.
* **[Rust Design Patterns](https://rust-unofficial.github.io/patterns/)** — idioms, anti-patterns, and architectural recipes.
* **[The Little Book of Rust Macros](https://veykril.github.io/tlborm/)** — deep dive into `macro_rules!` and proc macros.
* **[Effective Rust](https://www.lurklurk.org/effective-rust/)** — 35 crisp guidelines for experienced developers.

## Crates every Rust developer should know

| Category | Crates |
|---|---|
| Serialization | `serde`, `serde_json`, `toml` |
| Async & HTTP | `tokio`, `axum`, `reqwest`, `tower` |
| CLI | `clap` (derive API), `indicatif`, `dialoguer` |
| Errors | `thiserror` (libraries), `anyhow` / `eyre` (apps) |
| Observability | `tracing`, `tracing-subscriber` |
| Parallelism | `rayon` (`par_iter`), `crossbeam`, `parking_lot` |
| Data & iterators | `itertools`, `indexmap`, `smallvec`, `bytes` |
| Databases | `sqlx`, `rusqlite`, `sea-orm` |
| Testing & perf | `criterion`, `proptest`, `insta`, `mockall` |

## Power tooling

| Tool | What it does |
|---|---|
| `cargo clippy -- -W clippy::pedantic` | Teaches idiomatic Rust automatically |
| `cargo +nightly miri test` | Catches UB, leaks, and aliasing bugs in `unsafe` code |
| `cargo-expand` | Prints the exact Rust emitted by `derive` and `macro_rules!` |
| `cargo-flamegraph` | Visual CPU profiling flamegraphs |
| `criterion` | Statistically sound micro-benchmarks |
| `cargo-nextest` | Faster, cleaner parallel test runner |
| `cargo-audit` / `cargo-deny` | Security advisories, license checks, duplicate deps |
| `sccache` | Shared compilation cache across projects |

## Escalating project ideas

1. **CLI log analyzer** — streaming I/O, `clap`, `HashMap` aggregation, `BufRead`.
2. **`grep` / `ripgrep`-lite** — directory walking, zero-copy line matching, `rayon` parallelism.
3. **JSON/TOML formatter & validator** — recursive enums, `Display`, custom error types with line/column spans.
4. **Redis-compatible key-value server (RESP protocol)** — `tokio` TCP framing, shared `Arc<Mutex<HashMap>>`, TTL expiration.
5. **Bytecode VM for the capstone language** — stack machine, jump patching, disassembler, benchmarks against your tree-walker.
6. **Git object inspector** — binary parsing, zlib decompression, SHA-1, content-addressed storage.
7. **SQLite-like B-tree pager** — file-backed pages, serialization, cache eviction, property tests (`proptest`).
8. **Static HTTP server with graceful shutdown** — `tokio`, `CancellationToken`, range requests, `criterion` load testing.
9. **Procedural derive macro** — `syn` + `quote`, custom builder or validator derive, `trybuild` compile-fail tests.
10. **Lock-free ring buffer (SPSC)** — atomics, `Acquire`/`Release` ordering, `MaybeUninit`, verified with Miri.

## Practice venues & community

* **Practice:** [Exercism Rust Track](https://exercism.org/tracks/rust), [Advent of Code](https://adventofcode.com/), [rustlings](https://github.com/rust-lang/rustlings), [CodeCrafters](https://codecrafters.io/).
* **Community:** [This Week in Rust](https://this-week-in-rust.org/), [users.rust-lang.org](https://users.rust-lang.org/), the official [Rust Discord](https://discord.gg/rust-lang), and Jon Gjengset's "Crust of Rust" YouTube series.

> [!COMPARE]
> Unlike ecosystems where mastering the language means memorizing quirks and footguns, mastering Rust is mostly learning to **trust the type system**. Every hour spent fighting the borrow checker early pays back tenfold in code you can refactor fearlessly months later.

> [!WARNING]
> **Avoid premature complexity.** Don't reach for `unsafe`, custom lifetimes on every struct, or `async` when plain owned types and `std::thread` solve the problem cleanly. Idiomatic expert Rust is often *simpler* than intermediate Rust.

> [!EXPERT]
> Reading standard library implementations (`Vec`, `Option`, `Result`, `Mutex`, `Arc`) via rust-analyzer "Go to Definition" is one of the highest-leverage ways to level up. The stdlib is remarkably readable, thoroughly commented with `// SAFETY:` proofs, and sets the conventions for the entire ecosystem.

```quiz
? You are building a reusable library crate. What is the most idiomatic error strategy?
- Return `anyhow::Result<T>` from every public function
- Return `Result<T, String>` everywhere
+ Define a typed error enum (e.g. with `thiserror`) implementing `Display` and `std::error::Error`
- Panic on invalid input so callers don't need `?`
> Libraries should expose structured, matchable error types (`thiserror` or manual impls) so callers can react programmatically. Applications at the top level can erase them with `anyhow`.

? Your single-threaded CLI parses 200 MB of local files and is CPU-bound. Which concurrency tool fits best?
- Wrap everything in `tokio` async tasks
+ `rayon` (`par_iter`) or `std::thread::scope`
- `Rc<RefCell<...>>` across threads
- Put a single `Mutex` around the entire parser loop
> Async shines for high-concurrency I/O-bound workloads. For CPU-bound data parallelism, OS threads or `rayon` avoid executor overhead and saturate all cores cleanly.
```

## Congratulations

You've walked through ownership, borrowing, algebraic data types, error handling, collections, traits, iterators, lifetimes, smart pointers, concurrency, macros, `unsafe`, type-level design, and a working interpreter. Open a blank `cargo new` project and build something real — welcome to Rust!
