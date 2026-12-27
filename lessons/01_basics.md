<!-- minutes: 12 -->
# Basics: syntax, types & expressions

The goal of this lesson is to get the syntax out of the way fast. Skim the parts you can guess and slow down at the **⚠️ Gotcha** and **🧠 Expert** boxes. That's where Rust differs from what you know.

## Variables, mutability & shadowing

```rust
fn main() {
    let x = 5;          // immutable binding, type inferred as i32
    // x = 6;           // ❌ error[E0384]: cannot assign twice to immutable variable
    let mut y = 5;      // opt-in mutability
    y += 1;

    let x = x * 2;      // shadowing: a NEW binding that hides the old one
    let x = "now a string"; // ...and it may even change type
    println!("{x} {y}");

    const MAX_USERS: u32 = 100_000; // compile-time constant, type required, SCREAMING_CASE
    static GREETING: &str = "hi";   // a single memory location with 'static lifetime
    println!("{MAX_USERS} {GREETING}");
}
```

Shadowing is idiomatic for **transforming** a value while keeping a good name: `let input = input.trim();` and then `let input: u32 = input.parse()?;`. It is not mutation. The old value still exists, you just can't name it.

> [!COMPARE]
> `let` ≈ `const` in JS / `final` in Java; `let mut` ≈ `let` in JS. Mutability is a property of the **binding**, and later of the **reference** (`&` vs `&mut`). There's no `const` correctness to bolt on afterwards, it's the default.

## Scalar types

| Kind | Types | Notes |
|---|---|---|
| Signed ints | `i8 i16 i32 i64 i128 isize` | `i32` is the default for literals |
| Unsigned ints | `u8 u16 u32 u64 u128 usize` | `usize` is for indexes and lengths |
| Floats | `f32 f64` | `f64` is the default |
| Boolean | `bool` | `true` / `false`, no truthiness |
| Character | `char` | a 4-byte **Unicode scalar value**, not a byte |
| Unit | `()` | "nothing", the type of statements and of functions with no return |

Literals can carry type suffixes and underscores: `1_000_000u64`, `0xff_u8`, `2.5f32`, `b'A'` (a `u8`).

> [!WARNING]
> **There are no implicit numeric conversions.** `let a: u64 = 1; let b: u32 = 2; a + b` does not compile. Convert explicitly:
> `a + b as u64` (`as` truncates or saturates silently, use it for "I know it fits"), or `u64::from(b)` / `u32::try_from(a)?` for lossless or checked conversion.
> Also, `if 1 { }` is an error, because conditions must be `bool`.

### Integer overflow

In **debug** builds, overflow **panics**. In **release** builds it wraps (two's complement). When overflow is part of your logic, say what you mean explicitly:

```rust
fn main() {
    let x: u8 = 250;
    println!("{:?}", x.checked_add(10));    // None: overflow detected
    println!("{}", x.wrapping_add(10));     // 4: modular arithmetic
    println!("{}", x.saturating_add(10));   // 255: clamps at the max
    let (v, overflowed) = x.overflowing_add(10);
    println!("{v} {overflowed}");           // 4 true
}
```

`checked_*` returns an `Option<T>`: `Some(value)` or `None`. You'll meet `Option` properly in lesson 04. For now, read it as "a value that may be absent".

## Compound types: tuples & arrays

```rust
fn main() {
    let pair: (i32, &str) = (42, "answer");
    let (n, label) = pair;                 // destructuring
    println!("{} {} / {n} {label}", pair.0, pair.1);

    let grid: [[u8; 3]; 2] = [[0; 3], [1, 2, 3]]; // fixed size, part of the type
    let first_row: &[u8] = &grid[0];       // a slice: a view into contiguous data
    println!("{grid:?} {} {}", first_row.len(), grid[1][2]);
    // grid[5][0];  // indexing is bounds-checked: this panics at runtime (or fails to compile if the index is constant)
}
```

Arrays `[T; N]` are fixed-size and live on the stack. For growable lists use `Vec<T>` (lesson 06). A **slice** `&[T]` is a pointer + length view into either one. Write functions that take slices, so they accept both.

## Functions & expressions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b              // no semicolon: this expression is the return value
}

fn describe(n: i32) -> &'static str {
    if n < 0 {
        return "negative"; // early return uses `return`
    }
    match n {
        0 => "zero",
        1..=9 => "small",   // inclusive range pattern
        _ => "large",       // `_` matches anything
    }
}

fn main() {
    let total = {
        let a = add(2, 3);
        a * 10           // a block evaluates to its last expression
    };
    let parity = if total % 2 == 0 { "even" } else { "odd" }; // `if` is an expression
    println!("{total} is {parity} and {}", describe(total));
}
```

> [!IMPORTANT]
> **The semicolon matters.** `a + b` is an expression with a value. `a + b;` is a statement whose value is `()`. If you see `expected i32, found ()`, you probably added a trailing `;` to the last line of a function.

Parameter types and return types are always written out. Inference only works *inside* function bodies. This is deliberate: signatures are the contract, and they keep compile errors local.

## Control flow

```rust
fn main() {
    // `loop` is an infinite loop that can BREAK WITH A VALUE
    let mut n = 1u32;
    let first_big_power = loop {
        n *= 2;
        if n > 1000 { break n; }
    };

    // `while` and `for` work as you'd expect. `for` iterates over anything iterable.
    for i in 0..3 { print!("{i} "); }        // 0 1 2  (exclusive)
    for i in (1..=3).rev() { print!("{i} "); } // 3 2 1 (inclusive, reversed)
    for (idx, ch) in "héllo".chars().enumerate() { print!("{idx}:{ch} "); }

    // Labeled breaks exit nested loops
    let grid = [[1, 2], [3, -4], [5, 6]];
    let mut found = None;
    'outer: for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v < 0 { found = Some((r, c)); break 'outer; }
        }
    }
    println!("\n{first_big_power} {found:?}");
}
```

There's no C-style `for (i = 0; i < n; i++)`. Use ranges. Iterators also remove the bounds checks that manual indexing would need.

## Printing & formatting

| Syntax | Meaning |
|---|---|
| `{}` | `Display`: user-facing output |
| `{:?}` / `{:#?}` | `Debug`: developer output / pretty-printed (`#[derive(Debug)]`) |
| `{name}` | inline capture of a variable in scope |
| `{:>8}` `{:<8}` `{:^8}` | right / left / center align, width 8 |
| `{:08.3}` | zero-pad to width 8, 3 decimal places |
| `{:x}` `{:b}` `{:e}` | hex, binary, scientific |

`println!`, `format!`, `write!`, `panic!`, `assert_eq!`… the `!` means **macro**. Macros can take a variable number of arguments, and the format string is checked **at compile time**.

> [!EXPERT]
> * **`!` (never type).** `panic!()`, `loop {}` without `break`, `return`, and `std::process::exit` have type `!`. It coerces to any type, which is why `let x: u32 = if ok { 5 } else { panic!() };` type-checks.
> * **Zero-sized types.** `()` occupies 0 bytes. A `HashMap<K, ()>` is literally how `HashSet<K>` is implemented, with no wasted memory.
> * **`usize` everywhere for indexing.** Indexing with `u32` is a type error by design, so you never accidentally truncate on 64-bit targets. Do `as usize` at the boundary.
> * **Release-mode wrapping is not UB.** Unlike C/C++ signed overflow, Rust's behaviour is always defined. Turn on `overflow-checks = true` in `[profile.release]` if you want panics in production too.

```quiz
? What does this function return? `fn f() -> i32 { let x = 3; x + 1; }`
- 4
- 3
+ It doesn't compile
- 0
> The trailing `;` turns `x + 1` into a statement, so the block evaluates to `()`. The compiler reports "expected `i32`, found `()`" and even suggests removing the semicolon.

? `let a: u8 = 200; let b: u8 = 100; let c = a + b;` in a **debug** build…
- c == 44 (wraps)
- c == 255 (saturates)
+ panics with "attempt to add with overflow"
- c == 300 because Rust promotes to u16
> Debug builds check overflow and panic. Release builds wrap to 44. Use `wrapping_add`, `checked_add` or `saturating_add` to make the intent explicit and consistent.

? Which line compiles?
- `let n: u64 = 5u32;`
- `if 1 { println!("yes"); }`
+ `let n: u64 = 5u32 as u64;`
- `let idx: u32 = 2; let v = [1, 2, 3][idx];`
> No implicit conversions anywhere: not between integer widths, not int→bool, and indexing requires `usize`.
```

## Your turn

Three exercises: expressions and control flow, the numeric type system, then shadowing and loops. Run `cargo run -- watch` and go.
