<!-- minutes: 15 -->
# Ownership: moves, copies & drops

Every value in Rust has exactly **one owner**. When the owner goes out of scope, the value is dropped. Assigning or passing a value **moves** ownership unless the type is `Copy`. That's the whole model. This lesson shows what it means at the machine level, because once you see the bytes, the compiler errors stop being mysterious.

## Stack, heap, and what a `String` really is

A `String` is not "a string". It is a 24-byte struct on the stack, `(ptr, len, cap)`, that owns a buffer on the heap.

```rust
use std::mem::size_of;

fn main() {
    let mut s = String::with_capacity(8);
    s.push_str("hi");
    println!("size_of::<String>() = {}", size_of::<String>()); // 24 on 64-bit targets
    println!("ptr={:p} len={} cap={}", s.as_ptr(), s.len(), s.capacity()); // len=2 cap=8

    let n = 42u64;            // lives entirely on the stack
    let b = Box::new(42u64);  // 8-byte pointer on the stack, 8 bytes on the heap
    println!("{n} {b} {}", size_of::<Box<u64>>()); // 8
}
```

```text
 stack: s                  heap (owned by s)
+------------+       +---+---+---+---+---+---+---+---+
| ptr  ------+-----> | h | i | . | . | . | . | . | . |
| len = 2    |       +---+---+---+---+---+---+---+---+
| cap = 8    |
+------------+
```

`Vec<T>` has the same layout. `Box<T>` is a single owning pointer. Whoever owns the stack part is responsible for freeing the heap part, exactly once.

## Moves: a memcpy plus a compile-time "do not touch"

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;              // copies the 24-byte (ptr, len, cap). The heap buffer is NOT copied.
    // println!("{s1}");      // ❌ error[E0382]: borrow of moved value: `s1`
    println!("{s2}");

    let a = 5;
    let b = a;                // i32 is Copy: both stay usable
    println!("{a} {b}");

    let s3 = s2.clone();      // explicit deep copy: a second heap allocation
    println!("{s2} {s3}");
}
```

A move is a **shallow, bitwise copy** of the stack part, after which the compiler treats the source as uninitialized. Nothing runs at runtime to "invalidate" `s1`, the check is purely static. Since `s1` is dead, its destructor never runs, so the buffer is freed exactly once, by `s2`. A `let mut` binding that was moved from can be assigned again, which makes it live again.

There are **no move constructors**. Every type can be moved by `memcpy`, and moving never runs user code. That is why `Vec` growth is a plain `realloc`, and why there is no `noexcept` dance.

> [!COMPARE]
> **C++:** `std::move` is just a cast. The move constructor runs arbitrary code, leaves the source "valid but unspecified", and the source's destructor still runs later. Rust moves are *destructive*: the source is gone, no destructor, no moved-from state to reason about.
> **Java / Python / JS:** `b = a` copies a reference, and both names alias one GC-managed object. In Rust, `b = a` transfers ownership, and sharing must be explicit (`&a`, or `Rc` in lesson 10).
> **Go:** assigning a slice copies its header (like a Rust move), but both headers keep aliasing the same backing array. Rust forbids that second, silent alias.

## Copy vs Clone

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point { x: f64, y: f64 }            // all fields are Copy, so Point may be Copy

#[derive(Debug, Clone)]
struct Player { name: String, pos: Point } // String isn't Copy, so Player can only be Clone

fn main() {
    let p = Point { x: 1.0, y: 2.0 };
    let q = p;                 // implicit bitwise copy: p is still valid
    let a = Player { name: "Ada".to_string(), pos: p };
    let b = a.clone();         // explicit: allocates a new String
    let c = a;                 // move: `a` is dead from here on
    println!("{p:?} {q:?} {b:?} {c:?}");
}
```

| | `Copy` | `Clone` |
|---|---|---|
| Invoked | implicitly, on every assignment or by-value pass | explicitly, `.clone()` |
| Semantics | always a bitwise copy | arbitrary code: deep copy, refcount bump… |
| Custom logic | impossible (marker trait) | you implement `clone` |
| Examples | integers, floats, `bool`, `char`, `&T`, tuples and arrays of `Copy` | `String`, `Vec<T>`, `Box<T>`, `Rc<T>` |

`Copy` requires `Clone` (`Copy` is a promise that `clone` is just `memcpy`). **`Copy` and `Drop` are mutually exclusive** (error E0184): a type with a destructor owns some resource, and an implicit bitwise duplicate would free it twice. That's also why `&T` is `Copy` but `&mut T` is not: duplicating an exclusive reference would break exclusivity.

**Know the price of a clone.** `Rc::clone`/`Arc::clone` bump a counter (Arc atomically). Cloning a `String` or `Vec` allocates and copies O(n) bytes. Many codebases write `Rc::clone(&x)` instead of `x.clone()` to make the cheap case visible at a glance. If you reach for `.clone()` only to silence the compiler, first ask whether a borrow would do (lesson 03).

## Ownership through function calls

Passing by value is a move into the parameter. Returning is a move out to the caller.

```rust
fn consume(s: String) -> usize { // takes ownership; s is dropped when the function returns
    s.len()
}

fn shout(mut s: String) -> String { // takes ownership, mutates, hands it back: no new allocation
    s.make_ascii_uppercase();
    s
}

fn peek(s: &str) -> usize { // only borrows (lesson 03)
    s.len()
}

fn main() {
    let a = String::from("hello");
    let n = consume(a);               // `a` moved into the parameter
    // consume(a);                    // ❌ error[E0382]: use of moved value: `a`
    let b = shout(String::from("hey")); // ownership flows in and back out
    println!("{n} {b} {}", peek(&b));
}
```

Rule of thumb for parameters: take `T` when the function stores or consumes the value, `&T` when it only reads, `&mut T` when it modifies in place. A function that takes `String` but only reads it forces every caller who wants to keep their string to clone it.

> [!WARNING]
> **Loops and `self` methods move too.** `for s in names { … }` consumes `names` (it calls `into_iter()`), so `names.len()` after the loop is E0382. Write `for s in &names` to borrow. Likewise, any method taking `self` by value (`into_iter`, `into_bytes`, `Option::unwrap`) consumes its receiver. Read the signature: `self` consumes, `&self` reads, `&mut self` modifies.

## RAII & `Drop`

Destruction is deterministic: when the owner's scope ends, `Drop::drop` runs, then the fields are dropped. Files close, locks release, memory frees, with no `finally`, `defer` or `with` needed.

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair { first: Noisy, second: Noisy }

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    {
        let _inner = Noisy("inner");
    }                                 // drop inner
    let pair = Pair { second: Noisy("p.second"), first: Noisy("p.first") };
    let v = vec![Noisy("v0"), Noisy("v1")];
    drop(pair);                       // drop p.first, drop p.second: field DECLARATION order
    println!("end of main");
}                                     // drop v0, drop v1, then b, then a
```

The rules: **locals drop in reverse declaration order** (like C++), **struct fields drop in declaration order** (unlike C++, which destroys members in reverse), and `Vec`/array elements drop front to back. `std::mem::drop` is literally `pub fn drop<T>(_x: T) {}`: it takes ownership and lets the parameter go out of scope. You can't call `x.drop()` yourself (E0040), so double drops are impossible. Destructors also run during panic unwinding.

## Partial moves

The compiler tracks ownership **per field** for locals, so you can move one field out and keep using the others.

```rust
#[derive(Debug)]
struct User { name: String, email: String, age: u32 }

fn main() {
    let u = User { name: "Ada".into(), email: "ada@example.com".into(), age: 36 };
    let name = u.name;              // move ONE field out
    println!("{name} {} {}", u.email, u.age); // the other fields are still usable
    // println!("{u:?}");           // ❌ error[E0382]: borrow of partially moved value: `u`
    let User { email, .. } = u;     // destructuring moves out what's left
    println!("{email}");
}
```

Two limits: you can't partially move out of a type that implements `Drop` (E0509, its `drop` needs every field intact), and you can't move out of something you only have a reference to (E0507). That second limit is where `std::mem` comes in.

## `mem::take`, `mem::replace`, `mem::swap`

Through a `&mut`, you may change a value but never leave a hole in it. These three functions move a value out **and put something valid back** in one step:

```rust
use std::mem;

struct Job { name: String, logs: Vec<String>, result: Option<String> }

fn finish(job: &mut Job) -> Vec<String> {
    // let logs = job.logs;     // ❌ error[E0507]: cannot move out of `job.logs` behind a mutable reference
    mem::take(&mut job.logs)    // move out, leave Vec::default() behind (no allocation)
}

fn main() {
    let mut job = Job { name: "build".into(), logs: vec!["compiling".into()], result: Some("ok".into()) };
    let logs = finish(&mut job);
    let old = mem::replace(&mut job.name, "deploy".into()); // move out, put a chosen value back
    let mut other = String::from("idle");
    mem::swap(&mut job.name, &mut other);                   // exchange two places
    let res = job.result.take();                            // Option::take is mem::take for Option
    println!("{logs:?} {old} {other} {} {res:?} {}", job.name, job.logs.len());
}
```

`mem::take` needs `T: Default` (empty `String`, empty `Vec`, `None`, `0`). None of them allocate, so `take` is a few word copies. This is the idiomatic way to "steal" a buffer from a struct field.

> [!EXPERT]
> * **Drop flags.** If a move is conditional (`if cond { consume(s) }`), the compiler can't know statically whether `s` still owns its buffer at scope end. It adds a hidden boolean on the stack, a *drop flag*, and checks it at scope exit. Unconditional moves need no flag, so in the common case ownership tracking costs nothing at runtime. (Pre-MIR Rust stored the flag *inside* the object, which bloated types.)
> * **`let _ = x;` vs `let _x = x;`.** `_` is not a variable, it's a pattern that binds nothing. `let _ = x;` does **not** move `x`: it stays usable and drops at scope end. `let _ = make_guard();` drops the temporary **immediately**, at the semicolon, while `let _g = make_guard();` keeps it alive to the end of the scope. `let _ = mutex.lock();` is the classic "my lock protects nothing" bug.
> * **No moving out of an index.** With `v: Vec<String>`, `let s = v[0];` is E0507. `v[0]` desugars to `*v.index(0)`, a place behind a reference, and moving out would leave a hole that `Vec`'s destructor would later free. The compiler can track locals and fields individually, not runtime indexes. Use `v.swap_remove(i)` (O(1)), `v.remove(i)` (O(n)), `mem::take(&mut v[i])`, `v.into_iter()`, or just borrow `&v[i]`.

```quiz
? `let a = vec![1, 2, 3]; let b = a; println!("{}", a.len());` What happens?
- Prints 3: `b` is a shallow copy and both point at the same buffer
- Prints 3: `vec!` values are Copy
+ Compile error E0382: `a` was moved into `b`
- Runtime panic: use after free
> Moving copies the (ptr, len, cap) header and statically invalidates `a`. Rust never lets two owners point at one buffer, so there is nothing to detect at runtime: the program doesn't compile.

? Which of these types can be `Copy`?
- `struct Tag { id: u32, label: String }`
- `&mut i32`
+ `(u8, char, &str)`
- Any type that implements `Drop`, if you derive `Copy` explicitly
> A tuple of `Copy` types is `Copy`, and `&str` is a shared reference, which is `Copy`. `String` isn't `Copy`, so neither is `Tag`. `&mut T` is never `Copy` because it must stay exclusive. `Copy` + `Drop` is rejected with E0184.
```

```quiz
? `let a = Noisy("a"); let b = Noisy("b");` and then the scope ends. In what order are they dropped?
- a, then b
+ b, then a
- Unspecified
- Neither: they leak unless you call `drop`
> Locals are dropped in reverse declaration order, so later values can safely refer to earlier ones. (Struct *fields*, on the other hand, drop in declaration order.)

? Given `fn lock() -> Guard`, where `Guard` releases a lock in `Drop`, what does `let _ = lock(); do_work();` do?
- Holds the lock until the end of the enclosing scope
+ Acquires the lock and releases it immediately, before `do_work()` runs
- Doesn't compile: unused value
- Holds the lock forever because the guard was never bound
> `_` binds nothing, so the returned temporary is dropped at the end of the `let` statement. Use a named binding like `let _guard = lock();` to keep it alive for the scope.
```

## Your turn

Three exercises. **ownership1** is make-it-compile: fix five use-after-move errors, each needing a different fix (borrow, clone, restructure). **ownership2** passes ownership in and out of functions and steals buffers with `mem::take`/`mem::replace`. **ownership3** builds RAII guards and makes you predict and control drop order.
