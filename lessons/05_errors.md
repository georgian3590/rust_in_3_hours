<!-- minutes: 12 -->
# Error handling: Result, Option & the ? operator

Rust has no exceptions. A function that can fail says so in its return type, and the caller cannot get at the value without deciding what to do about the failure. That sounds verbose, but with `?` and a handful of combinators it ends up shorter than `try`/`catch`, and every failure path is visible in the signature.

## Two kinds of failure

| | Recoverable | Unrecoverable |
|---|---|---|
| Mechanism | `Result<T, E>` (or `Option<T>`) returned as a value | `panic!`: unwinds the thread (or aborts) |
| Means | "this can legitimately happen": bad input, missing file, timeout | "this is a bug": broken invariant, index out of bounds |
| Caller | must handle it (the compiler insists) | doesn't; the thread dies, destructors run |

```rust
// Both are ordinary enums from the prelude:
enum Option<T>    { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

A panic is not a control-flow tool. Out-of-bounds indexing, `unwrap()` on `None`, integer overflow in debug builds and `RefCell` double borrows all panic, because each one means the program is already wrong. `std::panic::catch_unwind` exists for thread pools and FFI boundaries, not for business logic.

> [!COMPARE]
> * **Java:** `Result` is a checked exception that is just a value: you can store it, map it, collect it. No unchecked "surprise" category except panics.
> * **Go:** like `val, err :=`, except you *cannot* touch `val` without handling `err`, and `?` replaces `if err != nil { return err }`.
> * **C++:** `Result` ≈ `std::expected<T, E>` (C++23); `panic!` ≈ `std::terminate`-ish, but unwinding and running destructors by default.
> * **Python/JS:** exceptions are invisible in signatures. Here the type tells you exactly what can go wrong.

## unwrap, expect & when they're fine

```rust
fn main() {
    let port: u16 = "8080".parse().unwrap();              // panics with the Err's Debug on failure
    let home = std::env::var("HOME").expect("HOME should be set on Unix"); // panics with your message
    println!("{port} {home}");
}
```

`unwrap`/`expect` turn a recoverable error into a panic, so they assert "this can't fail". That is fine in tests, prototypes, and when an invariant guarantees success (`"127.0.0.1".parse::<IpAddr>()` of a literal, a regex you wrote by hand). Prefer `expect`, and phrase the message as the invariant you relied on ("config was validated at startup"). Never use them on user input, I/O, or network data.

## The ? operator

`?` is "return early on failure, otherwise unwrap":

```rust
use std::num::ParseIntError;

fn parse_pair(s: &str) -> Result<(i32, i32), ParseIntError> {
    let (a, b) = s.split_once(',').unwrap_or((s, ""));
    let a: i32 = a.trim().parse()?;   // on Err(e): return Err(From::from(e))
    let b: i32 = b.trim().parse()?;
    Ok((a, b))
}

fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?;        // on None: return None
    c.to_uppercase().next()
}

fn main() {
    println!("{:?}", parse_pair("3, 4"));   // Ok((3, 4))
    println!("{:?}", parse_pair("3, x"));   // Err(ParseIntError { kind: InvalidDigit })
    println!("{:?}", first_char_upper("ärger")); // Some('Ä')
}
```

The important detail: on the error path `?` calls **`From::from(e)`** on the error before returning it. That is how one function can call APIs with different error types and still return its own type: implement `From<TheirError> for MyError` and `?` converts for you.

> [!WARNING]
> `?` only works in functions whose return type can carry the failure. Using it in a `fn main()` that returns `()` gives "the `?` operator can only be used in a function that returns `Result` or `Option`". Also, `?` won't mix the two: on an `Option` inside a function returning `Result`, convert first with `.ok_or(err)?`.

## Combinators: transform without match

Most `match` blocks on `Option`/`Result` are one of these:

| Method | On | Does |
|---|---|---|
| `map(f)` | both | transform the success value |
| `map_err(f)` | Result | transform the error |
| `and_then(f)` | both | chain another fallible step (`f` returns `Option`/`Result`), aka flatMap |
| `filter(p)` | Option | `Some(x)` becomes `None` unless `p(&x)` |
| `ok_or(e)` / `ok_or_else(\|\| e)` | Option | `Option<T>` → `Result<T, E>` |
| `ok()` / `err()` | Result | `Result<T, E>` → `Option<T>` / `Option<E>` |
| `unwrap_or(v)` / `unwrap_or_else(\|\| v)` / `unwrap_or_default()` | both | extract with a fallback |
| `transpose()` | both | `Option<Result<T, E>>` ↔ `Result<Option<T>, E>` |
| `is_some_and(p)` / `is_ok_and(p)` | both | test without unwrapping |

```rust
fn main() {
    let raw: Option<&str> = Some(" 42 ");
    let n: u32 = raw
        .map(str::trim)                  // Option<&str>
        .and_then(|s| s.parse().ok())    // Option<u32>
        .filter(|&n| n > 0)              // still Option<u32>
        .unwrap_or(1);                   // u32
    println!("{n}");

    let width: Result<u32, String> = None::<u32>.ok_or_else(|| "width missing".to_string());
    println!("{width:?}");

    // Optional field that must be valid IF present:
    let timeout: Option<&str> = Some("30");
    let parsed: Result<Option<u64>, _> = timeout.map(|t| t.parse::<u64>()).transpose();
    println!("{parsed:?}"); // Ok(Some(30)); a None input gives Ok(None)
}
```

> [!WARNING]
> Arguments are evaluated **eagerly**. `opt.unwrap_or(expensive())` and `opt.ok_or(format!(...))` run `expensive()`/`format!` even when the value is present. Use the `_else` variants with a closure whenever the fallback allocates or computes.

## Custom error types

For a library, define an enum of everything that can go wrong. It needs `Debug`, `Display` (the human message) and the `std::error::Error` marker trait, plus `From` impls so `?` can convert:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingEquals(String),
    BadValue { key: String, source: ParseIntError },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingEquals(line) => write!(f, "expected `key=value`, got `{line}`"),
            ConfigError::BadValue { key, .. } => write!(f, "value for `{key}` is not a number"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadValue { source, .. } => Some(source), // the underlying cause
            _ => None,
        }
    }
}

fn parse_line(line: &str) -> Result<(String, i64), ConfigError> {
    let (key, value) = line
        .split_once('=')
        .ok_or_else(|| ConfigError::MissingEquals(line.to_string()))?;
    let value = value
        .trim()
        .parse()
        .map_err(|source| ConfigError::BadValue { key: key.trim().to_string(), source })?;
    Ok((key.trim().to_string(), value))
}

fn main() {
    println!("{:?}", parse_line("retries = 3"));
    match parse_line("retries = lots") {
        Ok(_) => {}
        Err(e) => println!("error: {e}; caused by: {}", e.source().unwrap()),
    }
}
```

Here `map_err` adds context (the key) that a bare `From<ParseIntError>` couldn't know. Use `From` when the conversion needs no extra context, `map_err` when it does.

> [!TIP]
> Convention for messages: lowercase, no trailing period, and **don't** repeat the source's message in your own `Display` if you also return it from `source()`. Reporters walk the chain and print each level; duplicating makes "invalid digit: invalid digit".

## Box\<dyn Error\> & main returning Result

When you don't need callers to match on variants (applications, scripts, tests), use a trait object. Any `E: Error` converts into `Box<dyn Error>` via `From` (and into `Box<dyn Error + Send + Sync>` when `E` is `Send + Sync`, which you want across threads), and so does a `&str`/`String`, so `?` just works across unrelated error types:

```rust
use std::error::Error;
use std::num::ParseIntError;

fn total(input: &str) -> Result<i64, Box<dyn Error>> {
    if input.is_empty() {
        return Err("no input".into());           // &str -> Box<dyn Error>
    }
    let mut sum = 0;
    for part in input.split(',') {
        sum += part.trim().parse::<i64>()?;      // ParseIntError -> Box<dyn Error>
    }
    Ok(sum)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{}", total("1, 2, 3")?);
    let err = total("1, x").unwrap_err();
    // Recover the concrete type at runtime if you need to:
    if let Some(pie) = err.downcast_ref::<ParseIntError>() {
        println!("bad number: {pie}");
    }
    Ok(())   // returning Err from main prints its Debug form and exits with code 1
}
```

## Collecting results

`Result<V, E>` implements `FromIterator<Result<T, E>>` whenever `V: FromIterator<T>`. So `collect()` can turn "many fallible values" into "one fallible collection", stopping at the first error:

```rust
fn main() {
    let good: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{good:?} {bad:?}");  // Ok([1, 2, 3]) Err(ParseIntError { kind: InvalidDigit })

    // Want ALL the errors (form validation)? Partition instead:
    let (oks, errs): (Vec<_>, Vec<_>) =
        ["1", "x", "3", "y"].iter().map(|s| s.parse::<i32>()).partition(|r| r.is_ok());
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();
    println!("{oks:?}, {} errors", errs.len());
}
```

The same works for `Option` (`Option<Vec<T>>`), and for `sum()`/`product()` (`Result<i32, E>`).

## The ecosystem: thiserror & anyhow

Writing `Display`/`Error`/`From` by hand gets old. Two crates are the de facto standard (not runnable here, the course is std-only):

```rust
// Libraries: a precise, matchable enum. `thiserror` generates Display, Error, source() and From.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("expected `key=value`, got `{0}`")]
    MissingEquals(String),
    #[error("value for `{key}` is not a number")]
    BadValue { key: String, #[source] source: std::num::ParseIntError },
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

// Applications: one opaque error type with context chains and backtraces.
use anyhow::{Context, Result};
fn load(path: &str) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading {path}"))
}
```

Rule of thumb: **thiserror for libraries** (callers may need to match), **anyhow for binaries** (you only need to report). Both are thin layers over exactly what you've just seen.

> [!EXPERT]
> * **What `?` desugars to.** Via the (unstable) `Try` trait: `match Try::branch(expr) { Continue(v) => v, Break(r) => return FromResidual::from_residual(r) }`. For `Result` that's `match expr { Ok(v) => v, Err(e) => return Err(From::from(e)) }`. The `From` call is why `?` composes, and also why type inference sometimes needs a hint (`Ok::<_, MyError>(x)` in closures).
> * **Source chains.** `source()` builds a linked list of causes. Walk it with `std::iter::successors(Some(&err as &dyn Error), |&e| e.source())`. `anyhow`'s `{:#}` and `eyre`'s reports do exactly this.
> * **Panics must not cross FFI.** Unwinding into C frames is undefined behaviour in C's world; since Rust 1.81 an unwind escaping an `extern "C"` function aborts the process. Wrap FFI entry points in `catch_unwind` and convert to an error code, or opt in with `extern "C-unwind"` when both sides support it.
> * **`Result` is `#[must_use]`.** Dropping one on the floor (`file.write_all(buf);`) warns. Discard deliberately with `let _ = ...;`. Put `#[must_use]` on your own types and functions too.
> * **Size matters.** Every `Result<T, E>` is at least as large as `E`, and is copied on the hot path even when it's `Ok`. Keep `E` small (box big payloads); Clippy's `result_large_err` flags this. `Box<dyn Error>` is a 16-byte fat pointer.

```quiz
? What does `?` do with the error before returning it?
- Nothing, the error type must match the function's error type exactly
+ It calls `From::from` on it, converting it into the function's error type
- It wraps it in a `Box<dyn Error>`
- It panics if the types differ
> `expr?` returns `Err(From::from(e))`. That's why implementing `From<ParseIntError> for MyError` lets `?` work on `parse()` calls inside a function returning `Result<_, MyError>`.

? You have `items: Vec<&str>` and write `let v: Result<Vec<u32>, _> = items.iter().map(|s| s.parse::<u32>()).collect();`. Items are `["1", "x", "y"]`. What is `v`?
- `Ok(vec![1])`, failures are skipped
- `Err` containing both errors
+ `Err` with the error for `"x"`, and `"y"` is never parsed
- It doesn't compile: `collect` can't produce a `Result`
> Collecting into `Result` short-circuits at the first `Err`. To skip failures use `filter_map(|s| s.parse().ok())`; to keep all errors, `partition`.

? Which is the better choice in a hot loop, where `cfg.name` is an `Option<String>`?
- `cfg.name.clone().unwrap_or(String::from("anon"))`
+ `cfg.name.clone().unwrap_or_else(|| String::from("anon"))`
> `unwrap_or`'s argument is evaluated (and allocated) every time, even when the value is `Some`. The closure in `unwrap_or_else` only runs on `None`.
```

## Your turn

Three exercises: `errors1` drills the combinators (no `match` allowed), `errors2` has you build a proper error enum with `Display`, `Error` and `From` so `?` can do the plumbing, and `errors3` ★ assembles a validation pipeline with collected results, source chains and downcasting.
