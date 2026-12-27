<!-- minutes: 15 -->
# Borrowing: references, slices & the aliasing rule

Moving values in and out of every function would be exhausting. **Borrowing** lets code use a value without owning it. The borrow checker enforces one rule at compile time, and that single rule rules out use-after-free, iterator invalidation and data races.

## `&` and `&mut`: shared vs exclusive

Forget "immutable vs mutable reference". The accurate mental model is:

* `&T` is a **shared** reference: many may exist at once, and through it you (usually) can't mutate.
* `&mut T` is an **exclusive** reference: while it's live, it is the *only* way to reach the value. Not even the owner can read it.

```rust
use std::cell::Cell;

fn main() {
    let mut v = vec![1, 2, 3];
    let a = &v;                  // shared borrow
    let b = &v;                  // as many as you like
    println!("{} {}", a.len(), b[0]);

    let m = &mut v;              // exclusive borrow
    m.push(4);
    // println!("{}", v.len());  // ❌ E0502: `v` is still exclusively borrowed (m is used below)
    m.push(5);
    println!("{v:?}");

    // `&` means SHARED, not immutable: Cell permits mutation through `&` (lesson 10).
    let counter = Cell::new(0);
    let (r1, r2) = (&counter, &counter);
    r1.set(r1.get() + 1);
    r2.set(r2.get() + 1);
    println!("{}", counter.get()); // 2
}
```

**The rules**, all checked at compile time:

1. At any moment a value has either any number of `&T`, or exactly one `&mut T`. Never both. ("Aliasing XOR mutation.")
2. A reference can never outlive the value it points to.
3. While borrowed, the owner is restricted as well: it can't move or mutate the value while shared borrows are live, and can't even read it while an exclusive borrow is live.

> [!COMPARE]
> **C++:** `const T&` promises *you* won't mutate, but someone else may, so the compiler must assume aliasing. `&mut T` is a guarantee that nobody else can observe the value, like `restrict` but checked.
> **Java / Go / Python / JS:** any number of references can mutate the same object at any time. That's how a `ConcurrentModificationException` (Java) or a data race (Go) happens. Rust rejects those programs before they run.

## Borrows end at their last use (NLL)

Since Rust 2018 a borrow lasts until the last place it's *used*, not until the end of its lexical scope. This is called **non-lexical lifetimes**.

```rust
fn main() {
    let mut scores = vec![10, 20, 30];
    let first = &scores[0];        // shared borrow starts...
    println!("first = {first}");   // ...and ends here, at its last use
    scores.push(40);               // ✅ fine

    let last = scores.last().unwrap();
    // scores.push(50);            // ❌ E0502: `last` is still used on the next line
    println!("last = {last}");
}
```

Most borrow errors are fixed by **reordering**: finish using the reference before you mutate, or copy the value out (`let first = scores[0];` copies an `i32`) instead of holding a reference to it.

> [!WARNING]
> **Why `push` invalidates references.** `let first = &v[0]; v.push(9); println!("{first}");` looks harmless, but `push` may reallocate the buffer and free the old one, leaving `first` pointing at freed memory. In C++ that's undefined behaviour that passes tests until it doesn't. In Rust it's E0502. The rule isn't pedantry: the borrow checker can't see whether a reallocation will happen, so it forbids the pattern.

## Reborrowing and auto-ref

`&mut T` is not `Copy`, yet you can pass the same `&mut` to several calls. The compiler inserts a **reborrow**, `&mut *r`, a fresh, shorter borrow derived from `r`:

```rust
fn add_one(v: &mut Vec<i32>) {
    v.push(1);
}

fn main() {
    let mut v = Vec::new();
    let r = &mut v;
    add_one(r);         // really add_one(&mut *r): `r` is reborrowed, not moved
    add_one(r);         // so it's still usable
    let shared = &*r;   // explicit shared reborrow: `r` is frozen while `shared` lives
    println!("{}", shared.len());
    r.push(2);
    println!("{v:?}");  // [1, 1, 2]
}
```

Method calls do the referencing for you. `v.len()` is `Vec::len(&v)`, and `v.sort()` is `<[i32]>::sort(&mut *v)`. The receiver is auto-referenced (`&`, `&mut`) and auto-dereferenced through as many layers as needed. That's why `(&&&s).len()` works and Rust has no `->` operator. For arguments, **deref coercion** converts `&String` to `&str`, `&Vec<T>` to `&[T]`, and `&Box<T>` to `&T`.

## Slices: borrowed views

A slice is a **fat pointer**: `(ptr, len)`, 16 bytes on 64-bit targets. `&str` is a slice of UTF-8 bytes, `&[T]` a slice of `T`, and `&mut [T]` an exclusive view whose elements you can modify in place.

```rust
fn main() {
    let s = String::from("héllo world");
    let hello: &str = &s[0..6];      // BYTE range: 'é' takes 2 bytes
    let world = &s[7..];
    // let bad = &s[0..2];           // ❌ runtime panic: byte 2 is in the middle of 'é'
    let mut arr = [5, 4, 3, 2, 1];
    let tail: &[i32] = &arr[2..];
    println!("{hello}|{world}|{tail:?} {}", std::mem::size_of::<&[i32]>()); // 16
    let middle: &mut [i32] = &mut arr[1..4];
    middle.sort();                   // sorts just the view, in place
    println!("{arr:?}");             // [5, 2, 3, 4, 1]
}
```

Functions should accept the most general borrowed form:

| Instead of | Write | Why |
|---|---|---|
| `fn f(s: &String)` | `fn f(s: &str)` | also accepts literals and substrings |
| `fn f(v: &Vec<T>)` | `fn f(v: &[T])` | also accepts arrays and sub-slices |
| `fn f(b: &Box<T>)` | `fn f(b: &T)` | one less indirection |
| `fn f(s: String)` that only reads | `fn f(s: &str)` | callers keep their string |
| `fn f(v: &mut Vec<T>)` that never pushes | `fn f(v: &mut [T])` | asks only for what it needs |

Returning a slice ties it to the input: `fn first_word(s: &str) -> &str` returns a view into `s`, with no allocation. The compiler won't let that view outlive `s` (lesson 09 makes those relationships explicit).

## The bugs this rules out

The classic C++ iterator-invalidation bug:

```cpp
std::vector<int> v = {1, 2, 3};
for (int& x : v) {
    if (x == 2) v.push_back(4);  // may reallocate: x and the hidden iterator now dangle (UB)
}
```

The Rust equivalent doesn't compile, and the fixes say what you mean:

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    // for x in &v {
    //     if *x == 2 { v.push(4); }  // ❌ E0502: cannot borrow `v` as mutable, also borrowed as immutable
    // }
    let n = v.iter().filter(|x| **x == 2).count(); // fix 1: read first...
    for _ in 0..n {
        v.push(4);                                 // ...then mutate
    }
    for i in 0..v.len() {        // fix 2: indexes (the range is computed once, up front)
        if v[i] == 3 {
            v.push(5);
        }
    }
    v.retain(|x| *x != 1);       // fix 3: purpose-built APIs: retain, drain, dedup, extend...
    println!("{v:?}");           // [2, 3, 4, 5]
}
```

Dangling references are rejected the same way. Returning `&s` where `s` is a local is E0515 ("returns a reference to data owned by the current function"), and `let r; { let x = 5; r = &x; } println!("{r}");` is E0597 ("`x` does not live long enough"). The fix is to return an owned value, or to borrow from something the caller owns.

## Two `&mut` into one collection

The checker reasons about *places*, not runtime indexes, so `&mut v[0]` and `&mut v[5]` look like two exclusive borrows of `v`. When you know they're disjoint, use an API that proves it:

```rust
fn main() {
    let mut v = [1, 2, 3, 4, 5, 6];
    // let (a, b) = (&mut v[0], &mut v[5]); // ❌ E0499: cannot borrow `v[_]` as mutable more than once
    let (left, right) = v.split_at_mut(3);  // two disjoint &mut [i32]
    left[0] += right[2];
    std::mem::swap(&mut left[1], &mut right[0]);
    v.swap(2, 3);                           // purpose-built for the common case
    if let Ok([a, b]) = v.get_disjoint_mut([0, 5]) {
        std::mem::swap(a, b);               // Rust 1.86+: N disjoint &mut by index, checked at runtime
    }
    println!("{v:?}");                      // [6, 4, 2, 3, 5, 7]
}
```

Struct fields are different: the compiler *does* track them separately, so `&mut s.a` and `&s.b` can coexist (**borrow splitting**). But a method call borrows the *whole* struct, because callers are checked against the signature, not the body:

```rust
struct Game { players: Vec<String>, log: Vec<String> }

impl Game {
    fn log_mut(&mut self) -> &mut Vec<String> { &mut self.log }

    fn announce(&mut self) {
        for p in &self.players {
            // self.log_mut().push(format!("hi {p}")); // ❌ E0502: `&mut self` borrows ALL of self
            self.log.push(format!("hi {p}"));          // ✅ disjoint fields: players (shared) + log (exclusive)
        }
    }
}

fn main() {
    let mut g = Game { players: vec!["Ada".into(), "Linus".into()], log: vec![] };
    g.announce();
    g.log_mut().push("done".into());
    println!("{:?}", g.log);
}
```

Workarounds when a method gets in the way: touch the fields directly, destructure (`let Game { players, log } = self;`), or make the helper an associated function that takes only the fields it needs.

> [!EXPERT]
> * **`&mut` is `noalias`.** rustc tells LLVM that a `&mut T` (and a `&T` to data without interior mutability) aliases nothing else. In `fn f(a: &mut i32, b: &i32) { *a += *b; *a += *b; }` the optimizer may load `*b` once and keep `*a` in a register. The C equivalent can't, because `a` and `b` might overlap. Rust gets `restrict` on every reference, with the compiler proving it's true.
> * **Two-phase borrows.** `v.push(v.len())` desugars to `Vec::push(&mut v, Vec::len(&v))`, which reads `v` while it's already mutably borrowed. It compiles because autoref'd `&mut` borrows start as *reserved* and only *activate* when the call happens, so shared reads in the arguments are allowed. It doesn't apply to an explicit `let r = &mut v; r.push(v.len());`.
> * **`split_at_mut` uses `unsafe` internally.** The checker can't prove two index ranges are disjoint, so std wraps a small, audited `unsafe` block in a safe API that checks `mid <= len`. That's the standard Rust move: keep the unsafety in one reviewed spot and expose a signature whose types make misuse impossible.

```quiz
? Does this compile? `let mut v = vec![1]; let r = &v[0]; println!("{r}"); v.push(2);`
+ Yes: the borrow `r` ends at its last use, before the push
- No: `r` is in scope until the end of the block, so `v` is still borrowed
- Only in release mode
- Yes, but it's undefined behaviour if `push` reallocates
> Non-lexical lifetimes: a borrow is live from its creation to its last use. Since `r` is never used after the `println!`, the `push` is fine. If you added `println!("{r}")` after the push, it would be E0502.

? Which signature is the most idiomatic for a function that counts the vowels in some text?
- `fn vowels(s: String) -> usize`
- `fn vowels(s: &String) -> usize`
+ `fn vowels(s: &str) -> usize`
- `fn vowels(s: &mut str) -> usize`
> `&str` accepts string literals, `&String` (via deref coercion) and substrings, and it doesn't force callers to give up ownership. `&String` adds an extra indirection and rejects literals and slices.
```

```quiz
? What does `&mut T` actually guarantee?
- That `T` can be mutated, nothing else
+ That this reference is the only live way to access the value
- That the value lives on the heap
- That no other thread can see the value, but other references in the same thread may
> `&mut` means *exclusive*: no other reference (shared or mutable, in any thread) can access the value while it's live. Mutation is permitted *because* access is exclusive.
```

## Your turn

**borrowing1** is make-it-compile: five borrow conflicts to fix by reordering, scoping or splitting borrows, without cloning. **borrowing2** writes functions that return sub-slices of their input. **borrowing3 ★** does in-place algorithms on `&mut [T]`, including one that needs two `&mut` into the same slice.
