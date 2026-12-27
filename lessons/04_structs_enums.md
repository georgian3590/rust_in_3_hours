<!-- minutes: 15 -->
# Structs, enums & pattern matching

Most OOP languages give you classes with inheritance and `null`. Rust gives you **product types** (structs: "this AND that"), **sum types** (enums: "this OR that"), and **exhaustive pattern matching**. Together they let you encode domain invariants directly in the type system so invalid states can't even compile.

## Structs and `impl` blocks

Rust has three struct forms: named-field, tuple (great for newtypes), and unit (zero-sized markers).

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, PartialEq)]
struct Meters(f64); // tuple struct / newtype: distinct type from f64

struct Marker; // unit struct: 0 bytes

impl Point {
    // Associated function (no `self`): called as Point::origin()
    fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // Shared borrow: read-only method
    fn distance(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }

    // Exclusive borrow: mutating method
    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }

    // By value: consumes `self` (moves or copies)
    fn into_tuple(self) -> (f64, f64) {
        (self.x, self.y)
    }
}

fn main() {
    let mut p = Point::origin();
    p.translate(3.0, 4.0);
    println!("dist = {}", p.distance(&Point::origin()));
    println!("{:?} {:?} size={}", Meters(5.0), p.into_tuple(), std::mem::size_of::<Marker>());
}
```

Field-init shorthand (`Point { x, y }`) works when variable names match field names, and struct update syntax (`Point { x: 1.0, ..p }`) copies or moves the remaining fields.

`#[derive(...)]` generates standard trait impls at compile time. Common derives: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Default`. (We'll dig into traits in lesson 07.)

> [!COMPARE]
> **Java/C#/TS:** there are no constructors, no `new` keyword, and no inheritance. `new()` is just a conventional associated function. Data and methods are separated (`struct` vs `impl`), and you can have multiple `impl` blocks for the same type (even across trait impls).

## Enums that carry data

In C/Java, an enum is basically a named integer. In Rust, each variant can carry completely different data: a true tagged union (algebraic sum type).

```rust
#[derive(Debug)]
enum Event {
    Quit,                          // unit variant
    KeyPress(char),                // tuple variant
    Click { x: i32, y: i32 },      // struct variant
    Resize(u32, u32),
}

fn describe(ev: &Event) -> String {
    match ev {
        Event::Quit => "quit".into(),
        Event::KeyPress(ch) => format!("key '{ch}'"),
        Event::Click { x, y } => format!("click at ({x}, {y})"),
        Event::Resize(w, h) => format!("resize {w}x{h}"),
    }
}

fn main() {
    let events = [Event::KeyPress('q'), Event::Click { x: 10, y: 20 }, Event::Resize(800, 600), Event::Quit];
    for ev in &events {
        println!("{}", describe(ev));
    }
}
```

`Option<T>` is just an enum in the prelude:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

There is no `null`. If a value might be absent, the type says `Option<T>`, and the compiler forces you to handle `None`.

## Exhaustive `match` and concise control flow

`match` must cover every possible value. When you add a variant to an enum, the compiler points to every `match` you need to update.

When you only care about one pattern, use the focused forms:

```rust
fn parse_port(raw: &str) -> Option<u16> {
    let Ok(port) = raw.parse::<u16>() else {
        return None; // `let ... else` keeps the happy path unindented (diverging else required)
    };
    Some(port)
}

fn main() {
    let p = parse_port("8080");
    if let Some(n) = p {
        println!("port {n}");
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }

    let is_ok = matches!(p, Some(1024..=65535));
    println!("\nvalid unprivileged: {is_ok}");
}
```

## Pattern matching power

Patterns work in `match`, `if let`, `let`, `while let`, `for`, and function parameters:

```rust
enum Msg {
    Data { bytes: Vec<u8> },
    Code(i32),
}

fn classify(msg: &Msg, nums: &[i32]) -> &'static str {
    match (msg, nums) {
        (Msg::Code(200..=299), _) => "ok",
        (Msg::Code(c @ (400 | 404)), _) if *c == 404 => "not found", // `@` binding + `|` + guard
        (Msg::Code(_), [first, .., last]) if first == last => "matching ends", // slice pattern
        (Msg::Data { bytes }, []) if bytes.is_empty() => "empty payload",
        (Msg::Data { .. }, [_, _]) => "data + pair", // `..` ignores remaining fields
        _ => "other",
    }
}

fn main() {
    println!("{}", classify(&Msg::Code(404), &[]));
    println!("{}", classify(&Msg::Code(500), &[7, 1, 2, 7]));
    println!("{}", classify(&Msg::Data { bytes: vec![] }, &[]));
}
```

> [!WARNING]
> **Match ergonomics & accidental moves.** Matching a value by value (`match opt { Some(s) => ... }`) *moves* the inner `String` out of `opt`. Matching a reference (`match &opt { Some(s) => ... }`) automatically binds `s: &String`. Also, in match arms, a lowercase identifier like `foo` is a **new variable binding** that matches anything, not a constant check. Only uppercase `const`s or paths match by value.

## Making illegal states unrepresentable

Instead of a "bag of booleans and Options":

```rust
// Bad: can be connected=true with socket=None, or error=Some with connected=true.
struct BadConn { connected: bool, socket: Option<i32>, error: Option<String> }

// Good: every variant holds exactly the data valid in that state.
enum Conn {
    Disconnected,
    Connected { fd: i32 },
    Failed { reason: String },
}
```

This eliminates entire classes of defensive `if` checks and impossible-branch bugs.

> [!EXPERT]
> * **Enum layout & niche optimization.** An enum's size is the largest variant + discriminant (aligned). When a variant has an unused bit pattern (a *niche*), Rust stores the tag there for free! `&T`, `Box<T>`, and `NonZeroU32` can never be zero, so `size_of::<Option<&T>>() == size_of::<&T>()` (8 bytes, zero overhead for "nullable" references) and `size_of::<Option<NonZeroU32>>() == 4`. `bool` only uses `0` and `1`, so `Option<bool>` is still 1 byte!
> * **`#[non_exhaustive]`.** Marking a public enum or struct `#[non_exhaustive]` tells downstream crates they must include a `_ => ...` wildcard arm (or use a constructor). It lets library authors add variants or fields without a breaking semver bump.

```quiz
? What is `std::mem::size_of::<Option<&str>>()` on a 64-bit platform?
- 24 bytes (16 for `&str` + 8 for discriminant alignment)
+ 16 bytes (same as `&str`, thanks to niche optimization)
- 17 bytes (16 + 1 tag byte)
- 8 bytes
> A `&str` contains a non-null pointer and a length. Rust uses the null pointer value to represent `None`, so `Option<&str>` adds zero bytes.

? What happens when you add a new variant to a crate-private enum and forget to update one `match`?
- It panics at runtime when the new variant arrives
- The compiler emits a warning and falls through to `_`
+ It fails to compile: `match` must be exhaustive
- It matches the first variant by default
> Exhaustive matching turns forgotten cases into immediate compile errors rather than silent runtime bugs.

? In `let target = 5; match x { target => println!("hit"), _ => println!("miss") }`, when does `"hit"` print?
- Only when `x == 5`
+ Always! `target` is a brand-new variable binding that shadows the outer `target`
- Never
- Only when `target` is `Copy`
> In a pattern, lowercase names create new bindings unless they name a `const` (usually `SCREAMING_CASE`) or a unit variant/struct. To compare against a runtime variable, use a match guard: `n if n == target => ...`.
```

## Your turn

Four exercises: `structs1` (constructor + `&self`/`&mut self`/`self` methods), `enums1` (data-carrying domain enum + exhaustive `match`), `enums2` (state machine whose transitions consume `self`), and `patterns1` ★ (slice patterns, guards, `@` bindings, and nested destructuring).
