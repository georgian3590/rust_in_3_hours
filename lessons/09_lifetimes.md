<!-- minutes: 12 -->
# Lifetimes: naming how long borrows live

Lifetimes are the most misunderstood feature of Rust, mostly because they look intimidating. Here is the truth: **a lifetime annotation never changes how long a value lives at runtime.** It is a purely compile-time label that tells the compiler how the lifetimes of borrowed *inputs* relate to borrowed *outputs*.

## Why annotations exist

When a function returns a reference derived from two input references, the compiler refuses to guess which one it borrows from:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("short");
        result = longest(&s1, &s2);
        println!("longest = {result}"); // valid here: both s1 and s2 are alive
    }
    // println!("{result}"); // ❌ E0597: `s2` does not live long enough
}
```

Read `<'a>` as: "there exists some borrow region `'a` such that `a` and `b` are both valid for at least `'a`, and the returned reference is valid for `'a`." At the call site, `'a` shrinks to the **intersection** (shorter) of the two input borrows.

## The three elision rules

You rarely write `'a` because the compiler fills it in automatically using three deterministic rules:

1. Each elided input reference gets its own distinct lifetime parameter: `fn f(x: &str, y: &str)` becomes `fn f<'a, 'b>(x: &'a str, y: &'b str)`.
2. If there is **exactly one** input lifetime, it is assigned to all output references: `fn trim(s: &str) -> &str`.
3. If one of the inputs is `&self` or `&mut self`, **its** lifetime is assigned to all output references.

If an output lifetime is still ambiguous after all three rules, you get E0106 ("missing lifetime specifier") and annotate it yourself.

## Structs holding references

A struct that stores a reference must declare a lifetime parameter, guaranteeing the struct cannot outlive the data it points to:

```rust
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    // Rule 3 ties the returned &str to `&self`, NOT to `'a`.
    // Wait: if we want callers to keep the slice after dropping Excerpt, write `-> &'a str`.
    fn text(&self) -> &'a str {
        self.part
    }

    // Notice `'_` (anonymous lifetime) says "there is a lifetime here, elide its name".
    fn announce(&self, note: &str) -> &str {
        println!("{note}");
        self.part
    }
}

fn main() {
    let book = String::from("Call me Ishmael. Some years ago...");
    let first = book.split('.').next().unwrap();
    let ex = Excerpt { part: first };
    println!("{} / {}", ex.text(), ex.announce("reading"));
}
```

## `'static`, lifetime bounds, and when to own

* **`&'static T`**: a reference valid for the entire program (e.g. string literals `"hi"`, or leaked/static data).
* **`T: 'static`**: a *bound* meaning "`T` contains no non-`'static` references." Owned types like `String`, `i32`, and `Vec<u8>` satisfy `T: 'static`! That's why `thread::spawn` requires `F: 'static`: the closure must not borrow short-lived stack variables, not because it must be a literal.
* **`T: 'a`**: any references inside `T` must live at least as long as `'a`.

> [!COMPARE]
> **C/C++:** returning a pointer to a local variable or dangling view (`std::string_view`) silently compiles and causes UB.
> **Go/Java/JS:** the GC keeps referenced objects alive forever if something holds a reference.
> Rust gives you C-speed zero-copy views (`&'a str`) with zero possibility of dangling pointers.

> [!WARNING]
> **You cannot return a reference to a local variable.** No lifetime annotation can fix `fn bad<'a>() -> &'a str { let s = String::from("x"); &s }` (E0515). Return `String` instead. And when a struct's lifetimes start infecting every caller in your codebase, stop fighting the borrow checker and store owned data (`String`, `Vec<T>`, or `Arc<T>`).

> [!EXPERT]
> * **Variance.** `&'a T` is *covariant* in both `'a` and `T` (a longer lifetime can stand in for a shorter one). `&'a mut T` is **invariant** in `T`: you cannot pass `&mut &'static str` where `&mut &'short str` is expected, or a callee could overwrite the slot with a short-lived reference and leave a dangling pointer once `'short` ends.
> * **Higher-ranked trait bounds (HRTB).** `fn apply(f: impl for<'a> Fn(&'a str) -> &'a str)` means "`f` works for *any* lifetime `'a` chosen inside `apply`", not just one fixed lifetime chosen by the caller.
> * **Lifetime erasure.** After borrow checking passes, all lifetimes vanish completely. They occupy zero bytes and emit zero instructions.

```quiz
? Which lifetime annotation makes `fn pick_first(a: &str, b: &str) -> &str { a }` accept a short-lived `b` while keeping the return value alive with `a`?
- `fn pick_first<'a>(a: &'a str, b: &'a str) -> &'a str`
+ `fn pick_first<'a, 'b>(a: &'a str, b: &'b str) -> &'a str`
- `fn pick_first<'a>(a: &'static str, b: &'a str) -> &'a str`
- No annotation is needed because of elision rule 2
> Tying both parameters to `'a` forces the return value to die when `b` dies. Giving `b` its own `'b` (or even just `b: &str`) tells the compiler the return value only borrows from `a`.

? Does `String` satisfy the bound `T: 'static`?
- No: a `String` created at runtime can be dropped before the program exits
+ Yes: `T: 'static` means `T` holds no borrowed references shorter than `'static` (owned data qualifies)
- Only if it is stored in a `static` item
- Only if it is empty
> `T: 'static` is a constraint on *borrowed references inside `T`*, not on how long a particular value actually stays in memory.

? Why is `&'a mut T` invariant in `T`?
- Because mutable references can only point to heap data
+ To prevent writing a shorter-lived reference into a slot whose owner expects a longer-lived one
- It isn't: `&'a mut T` is covariant just like `&'a T`
> If `&mut &'static str` coerced to `&mut &'short str`, a function could store a temporary string ref through the `&mut`, and the caller would keep holding a dangling `&'static str`.
```

## Your turn

Three exercises: `lifetimes1` (make-it-compile: add the exact right annotations, including tying outputs to only one input), `lifetimes2` (a zero-allocation struct holding `&'a str` that parses slices out of the input), and `lifetimes3` ★ (implement `Iterator<Item = &'a str>` for a borrowing splitter where items outlive the iterator itself).
