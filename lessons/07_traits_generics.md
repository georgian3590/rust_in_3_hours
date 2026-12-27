<!-- minutes: 18 -->
# Traits & generics: zero-cost polymorphism

Rust has no classes and no inheritance. Shared behaviour is expressed with **traits** (closer to Haskell type classes or Go interfaces, except checked explicitly and zero-cost by default). Generics are **monomorphized** at compile time, so abstract code compiles to the same machine code as hand-specialized functions.

## Defining and implementing traits

Traits can declare required methods, default methods, associated types, and associated constants:

```rust
trait Summary {
    const KIND: &'static str = "item"; // associated const with default

    fn title(&self) -> &str;

    // Default method built on top of required methods
    fn summarize(&self) -> String {
        format!("[{}] {}", Self::KIND, self.title())
    }
}

struct Article { headline: String }

impl Summary for Article {
    const KIND: &'static str = "article";
    fn title(&self) -> &str { &self.headline }
}

fn main() {
    let a = Article { headline: "Zero-cost Rust".into() };
    println!("{}", a.summarize());
}
```

## Generic bounds, `where` clauses, and `impl Trait`

```rust
use std::fmt::Display;

// Three ways to write a generic parameter bound:
fn print_a<T: Display>(x: &T) { println!("{x}"); }
fn print_b(x: &impl Display) { println!("{x}"); } // sugar for the form above (no turbofish)
fn print_pair<T, U>(a: &T, b: &U)
where
    T: Display + PartialEq,
    U: Display,
{
    println!("{a} / {b}");
}

// Return-position `impl Trait`: hides the concrete type while keeping static dispatch.
fn make_greeting(name: &str) -> impl Display {
    format!("Hello, {name}!")
}

fn main() {
    print_a(&42);
    print_b(&"hi");
    print_pair(&1, &2.5);
    println!("{}", make_greeting("Ferris"));
}
```

## Static vs dynamic dispatch (`dyn Trait`)

| Form | Dispatch | Memory | Heterogeneous collections? |
|---|---|---|---|
| `T: Trait` / `impl Trait` | Static (monomorphized) | Size of `T`, inlined | No: one concrete type per `Vec<T>` |
| `&dyn Trait` / `Box<dyn Trait>` | Dynamic (vtable pointer) | Fat pointer (data ptr + vtable ptr) | Yes: `Vec<Box<dyn Trait>>` |

A trait can be used as `dyn Trait` only if it is **dyn-compatible** (formerly "object safe"): no generic methods, no methods returning `Self` by value (unless bounded `where Self: Sized`), no associated constants, and every method takes a receiver like `&self`, `&mut self`, or `self: Box<Self>`.

```rust
trait Speak { fn speak(&self) -> &'static str; }
struct Dog;
struct Cat;
impl Speak for Dog { fn speak(&self) -> &'static str { "woof" } }
impl Speak for Cat { fn speak(&self) -> &'static str { "meow" } }

fn main() {
    let pets: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    for p in &pets {
        println!("{}", p.speak());
    }
    println!("&dyn Speak is {} bytes", std::mem::size_of::<&dyn Speak>());
}
```

## Core standard traits

| Trait | Purpose |
|---|---|
| `Debug` / `Display` | `{:?}` developer formatting vs `{}` user formatting |
| `Clone` / `Copy` | Explicit `.clone()` vs implicit bitwise copy |
| `PartialEq` / `Eq` | `==` vs full equivalence (floats are `!Eq` because `NaN != NaN`) |
| `PartialOrd` / `Ord` | `<` vs total order (required for `BTreeMap` keys and `.sort()`) |
| `Hash` | Hashing for `HashMap` / `HashSet` keys (must agree with `Eq`) |
| `Default` | Sensible empty/zero value (`Default::default()`) |
| `From<T>` / `Into<T>` | Infallible conversion (implementing `From` gives `Into` for free!) |
| `TryFrom<T>` / `TryInto<T>` | Fallible conversion returning `Result` |
| `AsRef<T>` | Cheap borrowed conversion (e.g. `impl AsRef<Path>`) |
| `Add`, `Sub`, `Mul`, `Neg`, `AddAssign` | Operator overloading in `std::ops` |

## Associated types vs generic traits, blanket impls & the orphan rule

* **Associated type** (`trait Iterator { type Item; }`): each type implements the trait **once**, with one chosen `Item`. Callers don't have to specify the extra type parameter.
* **Generic trait** (`trait From<T>`): one type can implement it **many times** (`String: From<&str>`, `String: From<char>`).
* **Supertraits**: `trait PrettyPrint: Display { fn pretty(&self); }` requires implementors to also implement `Display`.
* **Blanket impls**: `impl<T: Display> ToString for T { ... }` adds a trait to *every* type matching a bound.
* **Orphan rule**: you can implement trait `T` for type `S` only if **either `T` or `S` is defined in your crate**. This guarantees coherence (no two crates can write conflicting impls). Workaround: wrap the foreign type in a **newtype** (`struct MyVec(Vec<i32>);`).

> [!COMPARE]
> **Go:** interfaces are satisfied implicitly and always boxed into fat pointers.
> **Java/C#:** traits avoid fragile base-class hierarchies and don't force heap allocation or GC; you explicitly opt into `dyn Trait` when you want runtime polymorphism.
> **C++:** trait bounds are checked *at the generic definition site*, not only at instantiation, so you never get 200-line template substitution errors.

> [!WARNING]
> **Always implement `From`, not `Into`.** The stdlib has a blanket impl `impl<T, U: From<T>> Into<U> for T`. Implementing `From` gives you both directions. Also, if you implement `PartialEq` manually alongside `Hash`, both must agree: equal values *must* produce equal hashes.

> [!EXPERT]
> * **Monomorphization trade-off.** Calling `foo::<i32>` and `foo::<String>` generates two copies of `foo`'s machine code: zero runtime dispatch overhead and great inlining, at the cost of larger binaries and slower compiles. A classic trick to cut bloat is the **inner non-generic function**: `pub fn read(p: impl AsRef<Path>) { read_inner(p.as_ref()) }`.
> * **Fat pointer layout.** On 64-bit targets, `size_of::<&dyn Trait>()` is 16 bytes: one pointer to the concrete value, one pointer to its vtable (drop glue, size, align, and function pointers).
> * **`?Sized` and marker traits.** Type parameters default to `T: Sized`. Writing `T: ?Sized` lets a function accept dynamically sized types like `str`, `[u8]`, or `dyn Display` behind a reference. Marker traits (`Send`, `Sync`, `Copy`, `Unpin`) have no methods and exist purely to express compiler-checked properties.

```quiz
? Why is `Vec<Box<dyn Speak>>` needed instead of `Vec<dyn Speak>`?
- `dyn Speak` is only allowed in async code
+ `dyn Speak` is unsized (`!Sized`), so it cannot live directly in a `Vec` slot; `Box` gives it a fixed pointer size
- Traits can only be implemented for heap types
- `Vec` requires `Copy`
> Every concrete type inside a `Vec<T>` must have a single compile-time size. `Box<dyn Speak>` is a 16-byte fat pointer on the stack pointing to the heap-allocated value and its vtable.

? You implement `From<u16> for MyId`. Which trait do you get automatically?
- `TryFrom<MyId> for u16`
- `Display for MyId`
+ `Into<MyId> for u16`
- `AsRef<u16> for MyId`
> The standard library includes `impl<T, U: From<T>> Into<U> for T`. Always implement `From`, and callers can use either `MyId::from(x)` or `x.into()`.

? Why does Rust enforce the orphan rule?
- To stop generics from using too much memory
+ To prevent two independent crates from defining conflicting trait impls for the same type (coherence)
- To make `dyn Trait` faster
> Without coherence, linking two crates that both implemented `Display for Vec<i32>` would be ambiguous. Wrap foreign types in a newtype when you need a foreign trait on them.
```

## Your turn

Four exercises: `traits1` (define a trait with a default method and implement it for multiple types), `traits2` (generic functions with bounds, `where` clauses, and `Display`), `traits3` (operator overloading + `From`/`TryFrom`), and `traits4` ★ (`Vec<Box<dyn Trait>>` vs generic dispatch, associated types, and a blanket impl).
