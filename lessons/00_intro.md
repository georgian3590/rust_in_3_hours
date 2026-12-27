<!-- minutes: 8 -->
# Start here: how this course works

You already know how to program. You don't need another explanation of what a loop is. What you need is a fast map of **what is different in Rust and why**, plus enough hands-on reps that the borrow checker stops feeling like an adversary.

This course is built for that:

* **13 core lessons, about 3 hours.** Each lesson is dense, example-first, and compares Rust to languages you already know.
* **~40 test-driven exercises.** You edit real `.rs` files in your own editor. Tests define "done".
* **Expert insights** in every lesson (memory layout, zero-cost abstractions, API design) so you finish knowing *why*, not just *how*.
* **A capstone and a mastery roadmap** for when the 3 hours are up.

## The workflow

Keep this web app open in one window and your editor in another. For each lesson:

1. Read the lesson (5–10 min). Answer the **Quick check** quizzes; they're there to catch misconceptions early.
2. Scroll to **🛠 Exercises**. Each card shows the file to open, like `exercises/01_basics/basics1.rs`.
3. Edit the file until its tests pass. Get feedback in whichever way you like best:

```bash
# Option A: terminal watch mode (recommended). Re-checks on every save.
$ cargo run -- watch

# Option B: check one exercise
$ cargo run -- run basics1

# Option C: in this web app, press "Check" or toggle "Auto-check on save"
```

4. Stuck for more than ~5 minutes? Hit **💡 Hint**. Still stuck? **🔑 Solution** shows the reference answer. Read it, close it, then write it yourself.

> [!TIP]
> Start the **timer** in the sidebar. A visible clock is surprisingly good at keeping you from rabbit-holing. If an exercise eats more than 10 minutes, peek at the hint and move on. You can come back later.

## Tooling in 60 seconds

| Tool | What it is | You'll use it for |
|---|---|---|
| `rustup` | Toolchain manager (like `nvm`/`pyenv`) | `rustup update`, installing components |
| `cargo` | Build tool + package manager (like `npm` + `make`) | `cargo new`, `cargo build`, `cargo test`, `cargo run` |
| `rustc` | The compiler | Rarely called directly (the runner does it for you) |
| `clippy` | Linter with ~700 lints | `cargo clippy`, which teaches idiomatic Rust |
| `rustfmt` | Formatter, no config wars | `cargo fmt` |
| `rust-analyzer` | Language server for your editor | Inline types, go-to-def, quick fixes |

> [!IMPORTANT]
> Install the **rust-analyzer** extension in your editor (VS Code, Zed, Neovim, JetBrains RustRover…). Every exercise is registered as a Cargo test target, so you get full IDE support inside each exercise file: inline type hints, red squiggles, and "fill match arms" quick fixes.

## The Rust mental model in one screen

If you remember nothing else, remember these seven ideas. Every lesson expands one of them.

1. **No garbage collector, no manual `free`.** Every value has exactly one *owner*; when the owner goes out of scope, the value is dropped (destructor runs). This is C++ RAII, enforced by the compiler.
2. **Aliasing XOR mutation.** At any moment you can have *many shared references* (`&T`) *or* *one mutable reference* (`&mut T`), never both. This single rule eliminates data races and iterator invalidation at compile time.
3. **Everything is an expression.** `if`, `match`, and blocks return values. No ternary operator needed.
4. **No null, no exceptions.** Absence is `Option<T>`, failure is `Result<T, E>`. The `?` operator makes propagating errors a single character.
5. **Traits, not inheritance.** Behaviour is shared through traits (like interfaces + type classes). Generics are monomorphized, so they're as fast as hand-written code.
6. **Immutable by default.** `let x = 5;` cannot change. You opt into mutation with `mut`, and it's visible in every signature.
7. **If it compiles, it usually works.** The compiler is strict so that runtime is boring. Treat compiler errors as a pair programmer. Rust's error messages are famously good, so *read them fully*.

```rust
// A taste of everything above.
#[derive(Debug)]
struct User {
    name: String,
    age: u32,
}

fn find_adult<'a>(users: &'a [User], name: &str) -> Option<&'a User> {
    users.iter().find(|u| u.name == name && u.age >= 18)
}

fn main() {
    let users = vec![
        User { name: "Ada".to_string(), age: 36 },
        User { name: "Linus".to_string(), age: 12 },
    ];

    match find_adult(&users, "Ada") {
        Some(user) => println!("found {user:?}"),
        None => println!("no adult with that name"),
    }

    let label = if users.len() > 1 { "many" } else { "one" }; // if is an expression
    println!("{label} users, all still owned by `users`: {}", users.len());
}
```

> [!COMPARE]
> **C++:** ownership/RAII will feel familiar; the borrow checker is "the rules you already follow, enforced".
> **Java/C#/Go:** no GC pauses, no null; you'll trade some upfront thinking about who owns data for predictable performance.
> **Python/JS/TS:** the type system is stricter and richer than TS (sum types, no `any`), and compile-time checks replace many unit tests.

## Course map

| # | Lesson | Big idea |
|---|---|---|
| 01 | Basics | Syntax, types, expressions, control flow |
| 02 | Ownership | Moves, copies, drops: who frees memory |
| 03 | Borrowing | References, slices, the aliasing rule |
| 04 | Structs & enums | Data modelling with algebraic types + `match` |
| 05 | Error handling | `Result`, `?`, custom errors |
| 06 | Collections & strings | `Vec`, `HashMap`, `String` vs `&str` |
| 07 | Traits & generics | Polymorphism, static vs dynamic dispatch |
| 08 | Closures & iterators | Functional Rust, zero-cost |
| 09 | Lifetimes | Making borrow relationships explicit |
| 10 | Smart pointers | `Box`, `Rc`, `RefCell`, `Arc`, interior mutability |
| 11 | Concurrency | Threads, channels, `Mutex`, `Send`/`Sync`, async |
| 12 | Advanced Rust | Macros, modules, `unsafe`, type-state, API design |
| 13 | Capstone | Build an interpreter end-to-end |
| 14 | Mastery roadmap | Where to go after the 3 hours |

```quiz
? In Rust, what happens to a heap-allocated `String` when its owning variable goes out of scope?
- The garbage collector frees it eventually
+ Its destructor (`drop`) runs immediately and the memory is freed
- It leaks unless you call `free()`
- It is moved to a global pool for reuse
> Rust uses deterministic destruction (RAII). When the owner goes out of scope, `drop` runs right then. There's no GC and no manual free.

? Which combination of references to the same value is allowed at the same time?
- One `&mut T` and one `&T`
- Two `&mut T`
+ Any number of `&T`, or exactly one `&mut T`
- Any combination, as long as you're single-threaded
> "Aliasing XOR mutation." Shared readers or a single writer, never both. This holds even in single-threaded code, because it also prevents iterator invalidation and dangling pointers.
```

## Warm-up exercise

The single exercise below checks your setup. Open it, read the comments, fix it, and watch it go green. Then click **Mark complete & continue**.
