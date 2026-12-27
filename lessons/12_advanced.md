<!-- minutes: 14 -->
# Advanced Rust: macros, modules, unsafe & type-level design

This lesson is a tour of the tools you use when you stop writing *programs* and start writing *libraries*: how code is organised and hidden, how it's tested, how to generate code with macros, how to step outside the compiler's guarantees with `unsafe` (and wrap that in a safe API), and how to push invariants into the type system so that misuse doesn't compile.

## Modules & visibility

A crate is a tree of modules rooted at `main.rs` or `lib.rs`. Unlike Java or Python, **files are not modules until you declare them** with `mod`. Everything is private by default, and privacy is scoped to the *module*, not the type: an item is visible in the module that defines it and in all of that module's descendants.

```rust
mod shop {
    pub mod cart {
        #[derive(Debug, Default)]
        pub struct Cart {
            pub owner: String,   // public field
            items: Vec<u32>,     // private field: outside `cart`, no literal construction
        }

        impl Cart {
            pub fn new(owner: &str) -> Self {
                Cart { owner: owner.to_string(), items: Vec::new() }
            }
            pub fn add(&mut self, cents: u32) {
                self.items.push(super::pricing::with_tax(cents)); // `super` = parent module
            }
            pub fn total(&self) -> u32 {
                self.items.iter().sum()
            }
        }
    }

    mod pricing {
        // visible to `shop` and its descendants (so `cart` may call it), not outside
        pub(super) fn with_tax(cents: u32) -> u32 {
            cents + cents / 5
        }
    }

    pub(crate) const CURRENCY: &str = "EUR"; // visible anywhere in this crate only

    pub use self::cart::Cart; // re-export: callers write shop::Cart
}

use shop::Cart;

fn main() {
    let mut c = Cart::new("ana");
    c.add(1000);
    // let bad = shop::cart::Cart { owner: "x".into(), items: vec![] }; // ❌ field `items` is private
    // shop::pricing::with_tax(1);                                         // ❌ module `pricing` is private
    println!("{} owes {} {}", c.owner, c.total(), shop::CURRENCY);
}
```

| Visibility | Visible in |
|---|---|
| (none) | the current module and its descendants |
| `pub(super)` | the parent module (and its descendants) |
| `pub(crate)` | the whole crate, never in the public API |
| `pub(in crate::a::b)` | that ancestor module |
| `pub` | everywhere the path is reachable |

**File layout.** `mod net;` in `src/lib.rs` loads `src/net.rs` (modern style) or `src/net/mod.rs` (older style). Inside `net.rs`, `mod tcp;` loads `src/net/tcp.rs`. Paths start with `crate::` (absolute), `self::`, or `super::`. External crates come from `Cargo.toml` and are used directly by name (`use serde::Serialize;`).

**Re-exports** decouple your public API from your file layout: keep `src/parser/lexer/token.rs` internal and expose it as `mycrate::Token` with `pub use parser::lexer::token::Token;` in `lib.rs`. This is what a crate's "prelude" module is.

> [!WARNING]
> `use` never loads a file, only `mod` does. And declare each file with `mod` **exactly once**: writing `mod util;` in two different modules creates two separate copies of the module (with distinct types!). Everyone else imports it via `use crate::util;`.

## Testing

Testing is built into the language and Cargo, so there's no framework to pick.

```rust
pub fn parse_port(s: &str) -> Result<u16, String> {
    s.parse().map_err(|e| format!("bad port {s:?}: {e}"))
}

fn checked_div(a: u32, b: u32) -> u32 {
    if b == 0 { panic!("division by zero") }
    a / b
}

#[cfg(test)] // compiled only for `cargo test`
mod tests {
    use super::*; // unit tests live inside the module, so they can test PRIVATE items

    #[test]
    fn parses() -> Result<(), String> { // tests may return Result and use `?`
        assert_eq!(parse_port("8080")?, 8080);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "division by zero")] // passes only if it panics with this text
    fn div_by_zero() {
        checked_div(1, 0);
    }

    #[test]
    #[ignore = "slow"] // run with `cargo test -- --ignored`
    fn exhaustive() {}
}
```

* **Integration tests** go in `tests/*.rs`. Each file is a separate crate that can only use your **public** API, exactly like a downstream user.
* **Doc tests**: code blocks in `///` comments are compiled and run by `cargo test` (library crates). Examples in docs can't silently rot. Hide setup lines with a leading `# `.
* `cargo test parse` runs tests whose name contains `parse`. `cargo test -- --nocapture` shows `println!` output from passing tests. `-- --test-threads=1` runs them serially (tests run in parallel threads by default, so don't share global state between them).

## Declarative macros: `macro_rules!`

Macros match on **token trees**, not text, and expand to syntax before type checking. Each rule is `(pattern) => { expansion }`. Captures have a *fragment specifier*:

| Specifier | Matches | Specifier | Matches |
|---|---|---|---|
| `expr` | an expression | `ident` | an identifier |
| `ty` | a type | `pat` | a pattern |
| `literal` | a literal | `block` | a `{ ... }` block |
| `path` | `a::b::C` | `lifetime` | `'a` |
| `vis` | a visibility (possibly empty) | `item` | a function, struct, impl… |
| `tt` | any single token tree | `meta` | attribute contents |

Repetitions use `$( ... ) sep rep` with `*` (zero or more), `+` (one or more), `?` (optional). A common idiom is `$(,)?` to allow a trailing comma.

```rust
// Variadic with recursion: peel one argument per step.
macro_rules! min_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let a = $x;
        let b = min_of!($($rest),+);
        if a < b { a } else { b }
    }};
}

// Generate items: one struct and its impl per invocation.
macro_rules! unit_type {
    ($(#[$meta:meta])* $vis:vis $name:ident($inner:ty), $suffix:literal) => {
        $(#[$meta])*
        $vis struct $name(pub $inner);
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}{}", self.0, $suffix)
            }
        }
    };
}

unit_type!(#[derive(Debug, Clone, Copy)] pub Celsius(f64), "°C");

// Hygiene: the macro's `tmp` and the caller's `tmp` are different variables.
macro_rules! double {
    ($e:expr) => {{ let tmp = $e; tmp * 2 }};
}

fn main() {
    println!("{}", min_of!(7, 3, 9, 4,)); // 3
    println!("{}", Celsius(21.5));        // 21.5°C
    let tmp = 10;
    println!("{}", double!(tmp + 1));     // 22: the caller's `tmp` is untouched
}
```

Note the double braces `{{ ... }}`: the outer pair delimits the expansion, the inner pair makes it a block *expression* so it can contain `let` statements. Arguments are captured as already-parsed fragments, so `double!(tmp + 1)` doubles `(tmp + 1)`, unlike a C preprocessor macro.

> [!COMPARE]
> **C/C++ `#define`** is textual substitution: no hygiene, no precedence safety, no recursion limits you can reason about. Rust macros are hygienic for local variables, operate on parsed fragments, and show up in error messages with their expansion. To *export* a macro from a library, mark it `#[macro_export]` and refer to your own items as `$crate::path` so it works from any caller.

## Procedural macros (overview)

When pattern matching isn't enough, a **proc macro** is a Rust function that receives a `TokenStream` and returns one, running inside the compiler. It must live in its own crate with `proc-macro = true`, and is usually written with `syn` (parsing) and `quote` (generating code). There are three kinds:

```rust
// 1. Derive: add impls for a type.        Used as: #[derive(Serialize)]
#[proc_macro_derive(Builder, attributes(builder))]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    let ast = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = &ast.ident;
    quote::quote! { impl #name { pub fn builder() -> /* ... */ } }.into()
}

// 2. Attribute: rewrite the annotated item. Used as: #[tokio::main], #[tracing::instrument]
#[proc_macro_attribute]
pub fn timed(attr: TokenStream, item: TokenStream) -> TokenStream { /* ... */ }

// 3. Function-like: arbitrary syntax.       Used as: sqlx::query!("SELECT ..."), html! { <div/> }
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream { /* ... */ }
```

Proc macros are powerful (sqlx checks your SQL against a live database at compile time) but cost compile time. Reach for a function, then a generic, then `macro_rules!`, and only then a proc macro.

## Unsafe Rust

`unsafe` doesn't switch anything off. The borrow checker, type checker and lifetime rules still apply. An `unsafe` block grants exactly **five extra abilities**:

1. Dereference a raw pointer (`*const T`, `*mut T`).
2. Call an `unsafe fn` (including foreign functions via FFI).
3. Read or write a `static mut`.
4. Implement an `unsafe trait` (like `Send` or `Sync`).
5. Read a field of a `union`.

`unsafe` means **"I, the programmer, uphold the invariants the compiler can't check."** The idiom is to keep unsafe code small, document *why* it's sound with a `// SAFETY:` comment, and wrap it in a safe API whose signature makes misuse impossible. The textbook example is `split_at_mut`, which the borrow checker can't verify (it sees two `&mut` into one slice) but which is sound because the halves don't overlap:

```rust
fn split_at_mut<T>(v: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = v.len();
    assert!(mid <= len, "mid out of bounds"); // the safe wrapper enforces the precondition
    let ptr = v.as_mut_ptr();
    // SAFETY: `ptr` is valid for `len` elements; [0, mid) and [mid, len) don't
    // overlap, and both borrows are tied to the lifetime of `v`.
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut data = [1, 2, 3, 4, 5];
    let (left, right) = split_at_mut(&mut data, 2);
    left[0] = 10;
    right[0] = 30;
    println!("{data:?}"); // [10, 2, 30, 4, 5]
}
```

Creating a raw pointer is safe (`&x as *const i32`, `v.as_mut_ptr()`); only *dereferencing* it is unsafe. Since edition 2024, the body of an `unsafe fn` is no longer implicitly an unsafe block (you write `unsafe { }` inside it too), and `extern` blocks must be written `unsafe extern "C" { ... }`.

**Miri** (`rustup +nightly component add miri`, then `cargo +nightly miri test`) is an interpreter for Rust's intermediate representation that detects undefined behaviour at runtime: out-of-bounds access, use-after-free, invalid values, data races, and violations of the aliasing rules. Run it on every crate that contains `unsafe`.

> [!WARNING]
> **Soundness is a property of the safe API, not of the unsafe block.** If *any* safe caller can trigger undefined behaviour through your function (say, by passing `mid > len` when you forgot the `assert!`), your code is unsound, even if your own tests never do that. Reading uninitialised memory, creating two live `&mut` to the same data, or making a `bool` that isn't 0 or 1 are UB *immediately*, not "only if you use the value".

## Type-level design

Rust's type system is expressive enough to make many invalid states **unrepresentable**, at zero runtime cost.

**Newtypes** wrap a type in a one-field tuple struct to give it a distinct meaning: `struct UserId(u64);` and `struct OrderId(u64);` can't be mixed up, `struct Meters(f64)` can't be added to `Feet`, and `struct Email(String)` with a validating constructor guarantees every `Email` is valid. They're also how you implement a foreign trait for a foreign type (the orphan rule).

**Type-state** encodes a state machine in a type parameter. Methods exist only on the states where they make sense, and transitions consume `self`, so you can't keep using the old state:

```rust
use std::marker::PhantomData;

struct Idle;          // zero-sized marker types: they exist only at compile time
struct Authenticated;

struct Conn<State> {
    host: String,
    _state: PhantomData<State>, // "uses" State without storing one
}

impl Conn<Idle> {
    fn new(host: &str) -> Self {
        Conn { host: host.into(), _state: PhantomData }
    }
    fn login(self, _password: &str) -> Conn<Authenticated> { // consumes the Idle conn
        Conn { host: self.host, _state: PhantomData }
    }
}

impl Conn<Authenticated> {
    fn query(&self, q: &str) -> String {
        format!("{} <- {q}", self.host)
    }
}

fn main() {
    let conn = Conn::new("db.local");
    // conn.query("SELECT 1"); // ❌ no method `query` found for `Conn<Idle>`
    let conn = conn.login("hunter2");
    println!("{}", conn.query("SELECT 1"));
    println!("{} bytes", std::mem::size_of::<Conn<Authenticated>>()); // same as a String: 24
}
```

**Const generics** make values (integers, `bool`, `char`) type parameters. `[T; N]` is the built-in example. Here matrix dimensions are checked at compile time:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const K: usize> Matrix<R, K> {
    // (R x K) * (K x C) = (R x C). A dimension mismatch is a type error.
    fn mul<const C: usize>(&self, rhs: &Matrix<K, C>) -> Matrix<R, C> {
        let mut out = [[0; C]; R];
        for r in 0..R {
            for c in 0..C {
                out[r][c] = (0..K).map(|k| self.0[r][k] * rhs.0[k][c]).sum();
            }
        }
        Matrix(out)
    }
}

fn main() {
    let a = Matrix([[1, 2, 3], [4, 5, 6]]); // Matrix<2, 3>, inferred from the literal
    let b = Matrix([[1], [0], [2]]);        // Matrix<3, 1>
    println!("{:?}", a.mul(&b));            // Matrix([[7], [16]]): a Matrix<2, 1>
    // b.mul(&b);                           // ❌ expected `Matrix<1, _>`, found `Matrix<3, 1>`
}
```

**Sealed traits** let you publish a trait that downstream crates can use but not implement, so you can add methods later without a breaking change:

```rust
mod private { pub trait Sealed {} }          // public trait in a private module: unnameable outside
pub trait Shape: private::Sealed { fn area(&self) -> f64; }
impl private::Sealed for Circle {}
impl Shape for Circle { fn area(&self) -> f64 { 3.14159 * self.r * self.r } }
```

**Builders** handle many optional parameters (Rust has no default or named arguments): `Client::builder().timeout(5).retries(3).build()?`, with each setter taking and returning `self` by value. Combine with type-state to make required fields a compile-time requirement, which is exactly the next exercise.

**API guidelines** (rust-lang.github.io/api-guidelines), the short version:

* **C-COMMON-TRAITS**: eagerly derive `Debug`, `Clone`, `PartialEq`/`Eq`, `Hash`, `Default` (and `Copy`, `PartialOrd`/`Ord`, `Display` where they make sense). Downstream code can't add them later because of the orphan rule.
* **Accept generics, return concrete types**: `fn open(path: impl AsRef<Path>)`, `fn new(name: impl Into<String>)`, `fn extend(items: impl IntoIterator<Item = T>)`; but return `Vec<T>` or a named iterator type, not something the caller must guess.
* **Naming conversions**: `as_` (free, borrowed view), `to_` (expensive or allocating), `into_` (consumes `self`). Getters have no `get_` prefix.
* Use `#[must_use]` on results that are a bug to ignore and `#[non_exhaustive]` on public enums and structs that may grow.

> [!EXPERT]
> * **Zero-sized markers really are free.** `PhantomData<T>` and unit structs have size 0 and alignment 1; `Conn<Idle>` and `Conn<Authenticated>` have exactly the layout of their real fields. After monomorphisation the state transitions compile down to moves of the payload, often to nothing at all. `PhantomData` still matters to the compiler: it determines variance, auto traits (`PhantomData<Rc<()>>` makes a type `!Send`), and drop checking.
> * **UB that safe Rust rules out by construction**: use-after-free and double-free (ownership), iterator invalidation (no mutation while borrowed), data races (`Send`/`Sync`), null dereference (`Option<&T>` instead of null), out-of-bounds access (checked indexing), reading uninitialised memory (definite initialisation; `MaybeUninit<T>` is the explicit escape hatch), and invalid values like a `bool` holding 2. Because the optimiser assumes UB never happens, these aren't "crashes" but license for the compiler to miscompile surrounding code. The upside: `&mut T` is guaranteed unaliased, so LLVM gets `noalias` on every such parameter, which C needs `restrict` for.
> * **`#[repr(C)]` for FFI.** Rust's default layout is unspecified: the compiler may reorder fields to minimise padding (`struct { a: u8, b: u32, c: u8 }` is 8 bytes in Rust, 12 in C). `#[repr(C)]` gives C's in-order layout for structs passed across `extern "C"` boundaries; `#[repr(transparent)]` guarantees a newtype has its inner type's ABI; `#[repr(u8)]` pins an enum's discriminant. Niche optimisation makes `Option<&T>`, `Option<Box<T>>` and `Option<NonNull<T>>` pointer-sized, and FFI-compatible with a nullable C pointer.

```quiz
? In `mod geo { pub struct Point { x: i32 } }`, can code outside `geo` write `geo::Point { x: 1 }`?
- Yes, `Point` is `pub`
+ No: fields are private unless marked `pub`, so outside code can't construct or read `x`
- Only with `use geo::*`
- Only in the same file
> Making a struct `pub` doesn't make its fields public. That's what lets a type enforce invariants: outside code must go through your constructor (`Point::new`), which can validate.

? Inside an `unsafe { }` block, what changes?
- The borrow checker is disabled
- Bounds checks on slice indexing are removed
+ Five extra operations become available (deref raw pointers, call unsafe fns, mutable statics, unsafe trait impls, union fields); all other checks still apply
- Undefined behaviour becomes defined
> `unsafe` adds capabilities; it removes no checks. `v[i]` is still bounds-checked inside `unsafe` (use `get_unchecked` to opt out explicitly).

? With `struct Req<S> { url: String, _s: PhantomData<S> }` and `struct HasUrl;`, what is `size_of::<Req<HasUrl>>()` on a 64-bit target?
- 32: 24 for the `String` plus 8 for the marker
+ 24: `PhantomData` and the unit struct are zero-sized
- It depends on the state, so it's computed at runtime
> Markers exist only at compile time. Type-state gives you compile-time guarantees with the exact runtime layout of the payload.
```

## Your turn

Four exercises: `modules1` fixes visibility errors and wrong paths in a small module tree, `macros1` writes three `macro_rules!` macros (a `hashmap!` literal, a recursive variadic `max!`, and a newtype generator), `typestate1` ★ builds a request builder where `.send()` only exists once a URL has been set, plus a const-generic ring buffer, and `unsafe1` ★ implements a fixed-capacity stack on top of `MaybeUninit` with raw pointers and `// SAFETY:` comments.
