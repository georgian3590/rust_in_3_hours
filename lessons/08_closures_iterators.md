<!-- minutes: 15 -->
# Closures & iterators: functional Rust at C speed

Rust's iterator chains look like Java Streams or JS array methods, but they compile to the same machine code as a hand-written `for` loop. No allocation per step, no virtual calls, often no bounds checks. The trick is that closures are **ordinary structs** and iterator adapters are **generic types**, so the whole chain is monomorphized and inlined. This lesson covers both halves.

## Closure syntax & type inference

```rust
fn main() {
    let add = |a: i32, b: i32| -> i32 { a + b }; // fully annotated
    let square = |x| x * x;                      // types inferred from the first use
    let greet = || println!("hi");               // no parameters
    println!("{} {}", add(2, 3), square(7));
    greet();
    // square(2.0); // ❌ expected integer, found floating-point number
}
```

Unlike `fn` items, closures may omit parameter and return types. The compiler infers them **once**, from how the closure is used, and then they are fixed. A closure is not generic: `square` above is `i32 -> i32` forever.

## Capture modes

A closure can use variables from its environment. The compiler picks the **least powerful** capture that makes the body work:

```rust
fn main() {
    let name = String::from("Ferris");
    let mut count = 0;
    let data = vec![1, 2, 3];

    let show = || println!("{name}");  // only reads `name`: captures &name
    let mut bump = || count += 1;      // mutates `count`: captures &mut count
    let consume = move || data.len();  // `move`: takes ownership of `data`

    show();
    bump();
    bump();
    println!("{name} {count} {}", consume());
    // println!("{data:?}"); // ❌ borrow of moved value: `data`
}
```

The usual borrow rules apply to captures: while `bump` is alive (until its last use), nobody else may touch `count`. Note that `bump` itself must be declared `mut`, because calling it mutates its internal state.

`move` forces every captured variable to be taken **by value** (moved, or copied for `Copy` types). You need it whenever the closure must outlive the current stack frame: returning a closure, storing it in a struct, or sending it to another thread. Since edition 2021, closures capture **disjoint fields**: `|| println!("{}", self.name)` captures only `self.name`, not all of `self`.

## Fn, FnMut, FnOnce

Every closure implements one or more of three traits, chosen from **what the body does** with its captures:

| Trait | Body does | Callable | Example |
|---|---|---|---|
| `FnOnce` | moves a capture out | once | `move \|\| drop(s)` |
| `FnMut` | mutates a capture | many times, needs `&mut` | `\|\| v.push(1)` |
| `Fn` | only reads captures | many times, even concurrently | `\|x\| x + offset` |

They form a hierarchy: every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`. So a function asking for `FnOnce` accepts **any** closure, while one asking for `Fn` is the pickiest. As an API author, ask for the **weakest** bound you can: `FnOnce` if you call it once, `FnMut` if you call it repeatedly from one place, `Fn` only when you need shared access.

```rust
fn call_twice<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    let mut log = Vec::new();
    call_twice(|| log.push("tick")); // FnMut: mutates `log`
    println!("{log:?}");

    let s = String::from("owned");
    let give_away = move || s;       // FnOnce: returning `s` moves it out of the closure
    println!("{}", call_once(give_away));
}
```

> [!WARNING]
> **`move` does not decide the trait.** `move` controls *how* captures are stored (by value), while the body decides *which* traits are implemented. `let c = move || s.len();` owns `s` but only reads it, so it is `Fn` and can be called a thousand times. Conversely, a closure without `move` that does `drop(s)` still has to take `s` by value and is only `FnOnce`.

## Passing and returning closures

| Parameter type | Dispatch | Allocation | Use when |
|---|---|---|---|
| `F` with `F: Fn(i32) -> i32` (or `impl Fn(i32) -> i32`) | static, inlinable | none | the default |
| `&dyn Fn(i32) -> i32` | dynamic (vtable) | none | avoid code bloat, recursion, non-generic APIs |
| `Box<dyn Fn(i32) -> i32>` | dynamic | heap | storing closures of different types in a struct or `Vec` |
| `fn(i32) -> i32` | function pointer | none | plain functions and non-capturing closures only |

To **return** a closure, use `impl Fn...` when there's one concrete closure, or `Box<dyn Fn...>` when different branches return different closures:

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // without `move`, the closure would borrow `n`, a local that is about to die
}

fn make_op(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    match kind {
        "double" => Box::new(|x| x * 2),
        _ => Box::new(|x| x + 1), // a different closure type, so we need a trait object
    }
}

fn main() {
    let add5 = make_adder(5);
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![make_op("double"), make_op("inc"), Box::new(add5)];
    let result = ops.iter().fold(10, |acc, f| f(acc));
    println!("{result}"); // ((10 * 2) + 1) + 5 = 26
}
```

> [!COMPARE]
> In Java a lambda is an object implementing a functional interface, allocated on the heap. In JS and Python every closure captures its environment by reference, and a garbage collector keeps it alive. In C++ a lambda is an anonymous struct with an `operator()`, which is exactly Rust's model. The difference is that Rust **checks** your capture list: a C++ `[&]` lambda that outlives its stack frame is a dangling pointer, while in Rust it's a compile error that tells you to add `move`.

## The Iterator trait

The whole iterator ecosystem hangs off one required method:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // ...plus ~75 provided methods: map, filter, fold, collect, ...
}
```

Collections give you three ways to iterate, and the difference is ownership:

| Call | `for` sugar | Yields | Collection afterwards |
|---|---|---|---|
| `v.iter()` | `for x in &v` | `&T` | untouched |
| `v.iter_mut()` | `for x in &mut v` | `&mut T` | modified in place |
| `v.into_iter()` | `for x in v` | `T` | consumed (moved) |

`for` works on anything implementing `IntoIterator`. `for x in &v { body }` desugars to roughly:

```rust
let mut it = IntoIterator::into_iter(&v); // &Vec<T> implements IntoIterator<Item = &T>
while let Some(x) = it.next() {
    body
}
```

That's why `for s in names` followed by any use of `names` fails with "value used after move": `for` called `names.into_iter()`. Iterate over `&names` instead.

## Laziness and the adapter zoo

Adapters like `map` and `filter` don't do anything. They wrap the previous iterator in a new struct (`Map<Filter<Iter<i32>, F1>, F2>`), and work happens only when a **consumer** pulls items with `next`:

```rust
fn main() {
    let v = vec![1, 2, 3];
    let _lazy = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    }); // prints nothing: nobody called next()
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("{doubled:?}");
}
```

Laziness also means chains are single-pass and short-circuiting: `(1..).map(f).find(p)` runs `f` only until `p` matches, even on an infinite range.

```rust
fn main() {
    let v = [3, 1, 4, 1, 5, 9, 2, 6];

    let evens_sq: Vec<i32> = v.iter().filter(|&&x| x % 2 == 0).map(|x| x * x).collect(); // [16, 4, 36]
    let parsed: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect(); // [1, 3]
    let indexed: Vec<(usize, char)> = "ab".chars().enumerate().collect(); // [(0, 'a'), (1, 'b')]
    let pairs: Vec<(i32, char)> = [1, 2, 3].into_iter().zip("xy".chars()).collect(); // [(1, 'x'), (2, 'y')]
    let both: Vec<i32> = (1..3).chain(7..9).collect(); // [1, 2, 7, 8]
    let middle: Vec<i32> = v.iter().copied().skip(2).take(3).collect(); // [4, 1, 5]
    let prefix: Vec<i32> = v.iter().copied().take_while(|&x| x < 5).collect(); // [3, 1, 4, 1]
    let rest: Vec<i32> = v.iter().copied().skip_while(|&x| x < 5).collect(); // [5, 9, 2, 6]
    let words: Vec<&str> = ["a b", "c"].iter().flat_map(|s| s.split(' ')).collect(); // ["a", "b", "c"]
    let flat: Vec<i32> = vec![vec![1], vec![2, 3]].into_iter().flatten().collect(); // [1, 2, 3]
    let back: Vec<i32> = (0..10).rev().step_by(3).collect(); // [9, 6, 3, 0]
    let sums: Vec<i32> = v.windows(2).map(|w| w[0] + w[1]).collect(); // [4, 5, 5, 6, 14, 11, 8]
    let chunks: Vec<&[i32]> = v.chunks(3).collect(); // [[3, 1, 4], [1, 5, 9], [2, 6]]

    let mut it = v.iter().peekable(); // look at the next item without consuming it
    let mut rises = 0; // how many items are followed by a bigger one
    while let Some(x) = it.next() {
        if it.peek().is_some_and(|&next| next > x) {
            rises += 1;
        }
    }
    println!("{evens_sq:?} {parsed:?} {indexed:?} {pairs:?} {both:?} {middle:?} {prefix:?}");
    println!("{rest:?} {words:?} {flat:?} {back:?} {sums:?} {chunks:?} {rises}");
}
```

`windows` and `chunks` are slice methods, not iterator adapters: they need random access to the underlying memory.

> [!WARNING]
> **Reference soup.** `v.iter()` yields `&i32`, and `filter` hands its closure a reference *to the item*, so the closure gets `&&i32`. That's why you see `filter(|&&x| ...)` or `filter(|x| **x > 0)`. Arithmetic auto-derefs one level (`x * 2` works on `&i32`), comparisons don't (`x > 0` fails, `*x > 0` works). The cleanest fix is often `.copied()` (or `.cloned()`) early in the chain, so the rest of the pipeline works with plain values.

## Consumers & collect

```rust
fn main() {
    let words = ["apple", "bob", "kiwi", "banana", "fig"];

    let total_len: usize = words.iter().map(|w| w.len()).sum(); // 21
    let short = words.iter().filter(|w| w.len() <= 3).count(); // 2
    let csv = words.iter().fold(String::new(), |acc, w| {
        if acc.is_empty() { w.to_string() } else { acc + "," + w }
    });
    let any_k = words.iter().any(|w| w.starts_with('k')); // true, stops at "kiwi"
    let all_lower = words.iter().all(|w| w.chars().all(char::is_lowercase)); // true
    let first_b = words.iter().find(|w| w.starts_with('b')); // Some("bob")
    let pos = words.iter().position(|&w| w == "kiwi"); // Some(2)
    let longest = words.iter().max_by_key(|w| w.len()); // Some("banana")
    let shortest = words.iter().min_by_key(|w| w.len()); // Some("bob"): the FIRST minimum
    let (even, odd): (Vec<&str>, Vec<&str>) = words.into_iter().partition(|w| w.len() % 2 == 0);

    let temps = [21.5_f64, 19.0, 23.25];
    let hottest = temps.iter().copied().max_by(|a, b| a.total_cmp(b)); // f64 isn't Ord, so no .max()
    println!("{total_len} {short} {csv} {any_k} {all_lower} {first_b:?} {pos:?}");
    println!("{longest:?} {shortest:?} {even:?} {odd:?} {hottest:?}");
}
```

`collect` is generic over its **return type** (anything implementing `FromIterator`), so the annotation picks the container. Either annotate the binding or use the turbofish `collect::<Vec<_>>()`:

```rust
use std::collections::{HashMap, HashSet};

fn main() {
    let v: Vec<u32> = (1..=5).collect();
    let set: HashSet<char> = "hello".chars().collect();
    let s: String = ['h', 'i'].iter().collect();
    let lens: HashMap<&str, usize> = ["a", "bb"].into_iter().map(|w| (w, w.len())).collect();

    // Result<Vec<T>, E>: stops at the first Err and returns it. Option<Vec<T>> works the same way.
    let ok: Result<Vec<i32>, _> = "1 2 3".split(' ').map(str::parse::<i32>).collect();
    let bad: Result<Vec<i32>, _> = "1 x 3".split(' ').map(str::parse::<i32>).collect();
    let digits = ['1', '7'].iter().map(|c| c.to_digit(10)).collect::<Option<Vec<u32>>>();
    println!("{v:?} {} {s} {lens:?} {ok:?} {} {digits:?}", set.len(), bad.is_err());
}
```

Collecting into `Result<Vec<_>, _>` is the idiomatic way to "parse everything or fail", and it composes with `?`.

## Implementing Iterator for your own type

Implement `next` and you get all ~75 adapters for free:

```rust
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

fn main() {
    let odd: Vec<u32> = Countdown(5).filter(|n| n % 2 == 1).collect();
    let dot: u32 = Countdown(4).zip(Countdown(10)).map(|(a, b)| a * b).sum();
    println!("{odd:?} {dot}"); // [5, 3, 1] 90
    // One-off iterators without a named type:
    let powers: Vec<u32> = std::iter::successors(Some(1u32), |&p| p.checked_mul(10)).collect();
    println!("{}", powers.len()); // 10: stops when the next power overflows u32
}
```

For quick one-offs, `std::iter::from_fn(|| ...)` and `std::iter::successors` build an iterator from a closure.

> [!EXPERT]
> * **Iterator fusion.** `v.iter().map(|x| x * 2).filter(|x| x % 3 == 0).sum::<i32>()` monomorphizes into one loop: each adapter's `next` is inlined into the next, the closures are inlined into that, and the optimizer sees a plain loop over a pointer range. Because `slice::Iter` walks from a start pointer to an end pointer, there are **no bounds checks**, whereas `for i in 0..v.len() { v[i] }` needs one per access unless LLVM can prove it away. The result is frequently auto-vectorized. Iterators are not a convenience tax, they are often the fastest way to write a loop.
> * **Every closure has its own anonymous type**, a compiler-generated struct whose fields are the captures. `size_of_val(&closure)` is the size of its captures, and a non-capturing closure is zero-sized (and coerces to a `fn` pointer). Two textually identical capturing closures still have different types, which is why `if c { move |x| x + a } else { move |x| x - a }` fails to compile without `Box<dyn Fn>`.
> * **`move` and threads.** `std::thread::spawn` requires `F: FnOnce() + Send + 'static`. `'static` means the closure may not borrow locals, so in practice thread closures are `move` closures (lesson 11).
> * **Capability traits.** `size_hint()` returns `(lower, Option<upper>)` and lets `collect` preallocate. `ExactSizeIterator` adds `len()`, `DoubleEndedIterator` adds `next_back()` and enables `rev()` and `rfind()`, and `FusedIterator` promises `None` forever after the first `None`. Adapters forward these when they can: `map` keeps exact size, `filter` can't.

```quiz
? `let s = String::from("hi"); let c = move || s.len();` Which traits does `c` implement?
- Only `FnOnce`, because it is a `move` closure
- Only `FnMut`
+ `Fn` (and therefore also `FnMut` and `FnOnce`)
- None until it is called
> `move` only decides that `s` is stored by value inside the closure. The body merely reads `s`, so the closure is `Fn`, and every `Fn` is also `FnMut` and `FnOnce`.

? What does `v.iter().map(|x| println!("{x}"));` print for `v = vec![1, 2, 3]`?
- 1 2 3
+ Nothing, and the compiler warns that the iterator is unused
- It doesn't compile: `map` must return a value
- 1 2 3, then the warning
> Adapters are lazy. Nothing pulls items, so the closure never runs. Iterator adapters are `#[must_use]`. For side effects, use a `for` loop or `.for_each(...)`.

? `let names: Vec<String> = ...; for n in names { ... } println!("{}", names.len());` What happens?
- Prints the length
+ Compile error: `names` was moved by the `for` loop
- Runtime panic: the vector was drained
- Prints 0
> `for n in names` calls `names.into_iter()`, which consumes the vector and yields owned `String`s. Write `for n in &names` to borrow instead.
```

## Your turn

Three exercises. **closures1** practises returning, composing and passing closures, and fixing too-strict `Fn` bounds. **iterators1** gives you working imperative code to refactor into iterator chains, and a test forbids loops. **iterators2 ★** has you implement `Iterator`, a generic adapter, and `DoubleEndedIterator` for your own types.
