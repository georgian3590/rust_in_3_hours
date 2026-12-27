<!-- minutes: 12 -->
# Smart pointers & interior mutability

Normal references (`&T`, `&mut T`) borrow data without owning it. **Smart pointers** own the data they point to, implement `Deref` (so they behave like references) and `Drop` (so they clean up deterministically), and let you bend single-ownership or compile-time mutability rules safely when your data structure actually demands it.

## `Box<T>`, `Deref`, and deref coercion

`Box<T>` puts a single value on the heap and keeps an 8-byte owning pointer on the stack. Use it for:

* Recursive types (whose size would otherwise be infinite, like ASTs or linked lists).
* Large values you want to move cheaply without copying kilobytes on the stack.
* Trait objects (`Box<dyn Trait>`).

```rust
use std::ops::Deref;

enum List {
    Cons(i32, Box<List>),
    Nil,
}

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

fn greet(name: &str) { println!("hi {name}"); }

fn main() {
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    let _ = list;

    let b = MyBox(String::from("Rust"));
    greet(&b); // deref coercion chain: &MyBox<String> -> &String -> &str
}
```

## `Rc<T>` and `Weak<T>`: shared ownership on one thread

When a value has multiple owners (like nodes in a graph or observers on a subject), use `Rc<T>` (reference-counted pointer). `Rc::clone(&x)` is cheap: it increments a counter, never deep-copies `T`. When `strong_count` hits zero, `T` is dropped.

Cycles of `Rc` pointers never reach zero strong count and **leak memory** (note: leaking memory is memory-safe in Rust, though usually a bug). Break cycles with **`Weak<T>`**: parent pointers hold `Weak<Node>` (`Rc::downgrade`), and you call `.upgrade() -> Option<Rc<Node>>` to access them.

## Interior mutability: `Cell<T>` and `RefCell<T>`

Sometimes you need to mutate data behind a shared `&T` (for example, inside an `Rc<T>`, a cache, or a mock logger in tests):

* **`Cell<T>`**: for `Copy` types (or `take`/`replace`). Zero runtime borrow-check overhead; values are moved in/out instead of borrowed.
* **`RefCell<T>`**: enforces the exact same aliasing-XOR-mutation rule, **at runtime**. Calling `borrow()` while a `borrow_mut()` is active **panics** (use `try_borrow` / `try_borrow_mut` for non-panicking checks).
* **`Rc<RefCell<T>>`**: the idiomatic single-threaded combo for shared mutable graphs and trees.

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);

    a.borrow_mut().push(3);
    b.borrow_mut().push(4);
    println!("{:?} (strong = {})", shared.borrow(), Rc::strong_count(&shared));
}
```

## `Cow<'a, B>`: clone on write

`Cow<'a, str>` is an enum (`Borrowed(&'a str)` | `Owned(String)`) that avoids allocating on the common path when no mutation is needed:

```rust
use std::borrow::Cow;

fn normalize(s: &str) -> Cow<'_, str> {
    if s.contains(' ') {
        Cow::Owned(s.replace(' ', "_"))
    } else {
        Cow::Borrowed(s) // zero allocation!
    }
}

fn main() {
    let a = normalize("clean");
    let b = normalize("has space");
    println!("{} ({}), {} ({})", a, matches!(a, Cow::Borrowed(_)), b, matches!(b, Cow::Owned(_)));
}
```

## Which smart pointer?

| Need | Use | Thread-safe? |
|---|---|---|
| Unique heap ownership / recursive type | `Box<T>` | Yes (if `T: Send`) |
| Shared ownership, single thread | `Rc<T>` | No (`!Send`, `!Sync`) |
| Shared ownership, multi-threaded | `Arc<T>` | Yes (lesson 11) |
| Interior mutability for `Copy` values | `Cell<T>` | No (`!Sync`) |
| Interior mutability with runtime borrow check | `RefCell<T>` | No (`!Sync`) |
| Interior mutability across threads | `Mutex<T>` / `RwLock<T>` | Yes (lesson 11) |
| Break `Rc`/`Arc` cycles | `Weak<T>` | Matches parent |
| Borrow when possible, allocate only to mutate | `Cow<'a, B>` | Yes (if `B::Owned: Send`) |

> [!COMPARE]
> **C++:** `Box<T>` ≈ `std::unique_ptr<T>`, `Arc<T>` ≈ `std::shared_ptr<T>`, `Weak<T>` ≈ `std::weak_ptr<T>`. `Rc<T>` is a faster non-atomic `shared_ptr` that the compiler *proves* can't cross threads.
> **Java/JS/Python:** you never think about cycles or borrow checks, at the cost of a tracing GC.

> [!WARNING]
> **Don't hold a `RefCell` borrow across a call that might re-enter it.** `let r = cell.borrow(); helper(&cell);` will panic if `helper` calls `cell.borrow_mut()`. Drop the `Ref` / `RefMut` guard (or put it in a short block) before calling arbitrary code or callbacks.

> [!EXPERT]
> * **Why `Rc` and `RefCell` aren't thread-safe.** `Rc` updates its refcount with non-atomic arithmetic (faster, no CPU cache-line bouncing), so it is `!Send` and `!Sync`. `RefCell`'s borrow flag is also non-atomic, so it is `!Sync`. Attempting to send either to another thread is a compile error.
> * **`Rc::make_mut` & `Rc::try_unwrap`.** `Rc::make_mut(&mut rc)` gives copy-on-write mutation (no clone if `strong_count == 1`). `Rc::try_unwrap(rc)` recovers the inner `T` when you're the sole owner.
> * **`UnsafeCell<T>` is the foundation.** Every interior mutability primitive (`Cell`, `RefCell`, `Mutex`, `RwLock`, `OnceLock`, atomics) is built on `UnsafeCell<T>`, the *only* legal way in Rust to mutate through a `&T`. It also tells LLVM to disable read-only aliasing assumptions for that memory.

```quiz
? When does `RefCell<T>` detect two simultaneous mutable borrows?
- At compile time (E0499)
+ At runtime by panicking (or returning `Err` from `try_borrow_mut`)
- It allows them safely
- Only under Miri
> `RefCell` trades compile-time checking for runtime checking using a borrow counter inside the cell.

? Why does a parent pointer in an `Rc`-based tree use `Weak<Node>` instead of `Rc<Node>`?
- `Weak` is smaller on the stack
+ To break reference cycles so dropping the root frees the entire tree
- `Rc` cannot point to a struct containing a `Vec`
- `Weak` makes `Node` thread-safe
> If parent owns child (`Rc`) and child owns parent (`Rc`), neither strong count ever reaches 0. A `Weak` pointer doesn't keep the target alive.

? Which smart pointer lets you avoid allocating when an input string already satisfies a condition, while still owning a transformed `String` when it doesn't?
- `Box<str>`
- `Rc<str>`
+ `Cow<'_, str>`
- `RefCell<String>`
> `Cow` (clone-on-write) holds either `Borrowed(&str)` or `Owned(String)` and derefs transparently to `&str`.
```

## Your turn

Three exercises: `box1` (recursive `Expr` enum with `Box<Expr>`, `eval`, and `Display`), `rc1` (shared mutable state with `Rc<RefCell<T>>`), and `rc2` ★ (a tree with `Weak` parent pointers verifying strong/weak counts and zero leaks when dropped).
