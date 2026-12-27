<!-- minutes: 15 -->
# Fearless concurrency: threads, shared state, channels & async

Rust's concurrency story fits in one sentence: **a data race is a compile error.** The compiler knows nothing about threads. The guarantee falls out of ownership, borrowing, and two marker traits (`Send` and `Sync`) that the standard library uses to describe what may cross a thread boundary. This lesson covers the toolbox (threads, locks, channels, atomics), then explains exactly *why* it is sound, and ends with a primer on `async`/`.await`.

## Threads, `move` and `join`

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        // `move` transfers ownership of `data` into the closure (and the thread)
        data.iter().sum::<i32>()
    });
    let sum: i32 = handle.join().unwrap(); // join() -> Result<T, Box<dyn Any + Send>>
    println!("sum = {sum}");

    // A panic kills only its own thread. join() hands you the panic payload.
    let bad = thread::spawn(|| -> i32 { panic!("boom") });
    match bad.join() {
        Ok(v) => println!("got {v}"),
        Err(payload) => println!("worker panicked: {:?}", payload.downcast_ref::<&str>()),
    }
}
```

The signature explains the rules: `spawn<F, T>(f: F) -> JoinHandle<T> where F: FnOnce() -> T + Send + 'static, T: Send + 'static`. The thread may outlive the caller, so the closure must own everything it touches (`'static`). Without `move`, the closure would *borrow* `data` and you'd get `error[E0373]: closure may outlive the current function`. Dropping a `JoinHandle` detaches the thread, and when `main` returns the process exits, killing detached threads mid-flight.

To propagate a worker's panic, `handle.join().unwrap()` panics in the joining thread (with an unhelpful `Any { .. }` message). To re-raise the *original* payload unchanged, call `std::panic::resume_unwind(payload)` on the `Err`.

## Scoped threads: borrow the stack

Most "parallelise this loop" code doesn't need `'static` at all. `std::thread::scope` guarantees that every thread spawned inside it is joined before `scope` returns, so threads may **borrow** local data:

```rust
use std::thread;

fn main() {
    let mut nums: Vec<i64> = (1..=10).collect();

    // Read-only borrows: each thread sums one chunk.
    let total: i64 = thread::scope(|s| {
        let handles: Vec<_> = nums
            .chunks(3)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<i64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });

    // Mutable borrows of DISJOINT chunks: the borrow checker is happy.
    thread::scope(|s| {
        for chunk in nums.chunks_mut(4) {
            s.spawn(move || chunk.iter_mut().for_each(|x| *x *= 2));
        }
    }); // all threads joined here; if one panicked, scope() re-panics

    nums.push(0); // the borrows have ended, we own `nums` again
    println!("{total} {nums:?}");
}
```

The `move` in `s.spawn(move || ...)` moves the *reference* `chunk` into the closure, not the data. No `Arc`, no clones, no locks: `chunks_mut` hands out non-overlapping `&mut [T]`, so two threads can never alias.

## Shared mutable state: `Arc` + `Mutex`

When threads must share ownership of something that outlives any one scope, reach for `Arc<T>` (atomically reference-counted `Rc`). When they must also *mutate* it, put the data inside a `Mutex<T>`:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter); // bump the refcount, move the clone in
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1; // guard is a temporary: unlocked at the `;`
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("{}", *counter.lock().unwrap()); // 4000
}
```

The key design difference: **the data lives inside the mutex.** `lock()` returns a `MutexGuard<T>` that derefs to `T` and unlocks in its `Drop`. There is no way to reach the `u64` without holding the lock, and no way to forget to unlock.

> [!COMPARE]
> **C++/Go:** a `std::mutex` / `sync.Mutex` sits *next to* the data, and nothing stops you from touching the data without locking. In Rust that's not a convention, it's a type error.
> **Java:** `synchronized` is closer (RAII-like scope), but any thread can still read the field unsynchronized.
> **Python:** the GIL hides many races but not logical ones, and it serialises CPU-bound threads. Rust threads run truly in parallel.

`RwLock<T>` allows many readers (`read()`) *or* one writer (`write()`). It pays off only for read-heavy data with non-trivial critical sections; for tiny critical sections a `Mutex` is usually faster.

**Poisoning.** If a thread panics while holding a guard, the lock is marked *poisoned*, because the protected data might be half-updated. Later `lock()` calls return `Err(PoisonError)`. That's why you see `.lock().unwrap()` everywhere: propagate the panic. If you know the data is still valid, recover with `lock().unwrap_or_else(|e| e.into_inner())`.

> [!WARNING]
> **Guards live longer than you think.** `let g = m.lock().unwrap();` holds the lock until the end of the *block*. A guard created in a `match` scrutinee lives for the *whole match*:
> `match map.lock().unwrap().get(&k) { None => { map.lock().unwrap().insert(k, v); } ... }` locks twice on the same thread and **deadlocks** (std's `Mutex` is not reentrant). Bind the result first, or call `drop(guard)` explicitly. Keep critical sections short, and never hold a guard while doing I/O or (in async code) across an `.await`.

## Channels: share memory by communicating

`std::sync::mpsc` is a multi-producer, single-consumer queue. Clone the `Sender` for each producer. The receiver's iterator ends when **every** sender has been dropped:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<(usize, u64)>();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            let result = (1..=10u64).map(|n| n * id as u64).sum();
            tx.send((id, result)).unwrap(); // Err only if the receiver is gone
        }); // this thread's Sender drops here
    }
    drop(tx); // drop the original too, or the loop below waits forever

    let mut results: Vec<_> = rx.iter().collect(); // arrival order is nondeterministic
    results.sort();
    println!("{results:?}");
}
```

`mpsc::channel()` is unbounded; `mpsc::sync_channel(n)` is bounded and blocks senders when full (backpressure; `n = 0` is a rendezvous). Sending moves the value, so the sender can't touch it afterwards: ownership transfer *is* the synchronisation. The `Receiver` can't be cloned; to fan work out to several consumers, share it as `Arc<Mutex<Receiver<T>>>` (you'll do exactly that in `threads3`) or use `crossbeam-channel`.

## Atomics and memory ordering

For a single counter or flag, a lock is overkill. Atomics are lock-free and live happily in a `static`:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

static HITS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    HITS.fetch_add(1, Ordering::Relaxed); // one atomic read-modify-write
                }
            });
        }
    });
    println!("{}", HITS.load(Ordering::Relaxed)); // always 4000
}
```

Note that `fetch_add` takes `&self`: atomics are interior mutability that is safe to share. Every operation takes an `Ordering`, which says what *other* memory operations are guaranteed to be visible around it:

| Ordering | Guarantees | Use it for |
|---|---|---|
| `Relaxed` | The operation itself is atomic. No ordering with other memory. | Counters, statistics, ID generators |
| `Release` (store) / `Acquire` (load) | Everything written before the `Release` store is visible after an `Acquire` load that sees it | Publishing data: "fill the buffer, then set `ready`" |
| `AcqRel` | Both, for read-modify-write ops | `compare_exchange` in lock-free structures |
| `SeqCst` | Acquire/release plus one global order of all `SeqCst` ops | The safe default when you're unsure |

Rule of thumb: if the atomic *is* the data (a counter), `Relaxed` is fine. If the atomic *guards* other data (a flag that says "the vector is ready"), you need `Release`/`Acquire` or `SeqCst`. If you're writing your own lock-free queue, read Mara Bos' *Rust Atomics and Locks* first.

## `Send` and `Sync`, precisely

* **`T: Send`**: it is safe to *move* a `T` to another thread (transfer ownership).
* **`T: Sync`**: it is safe to *share* `&T` between threads. Formally, `T: Sync` if and only if `&T: Send`.

Both are **auto traits**: a struct is `Send`/`Sync` automatically when all of its fields are. A type opts out by containing something that isn't, and `unsafe impl Send for X {}` is you promising the compiler something it can't check.

| Type | `Send` | `Sync` | Why |
|---|---|---|---|
| `i32`, `String`, `Vec<T>` | yes | yes | plain owned data (given `T` is) |
| `Rc<T>` | no | no | non-atomic refcount: two threads cloning would race on the count |
| `Arc<T>` | if `T: Send + Sync` | if `T: Send + Sync` | atomic refcount; the `T` is shared, so it must be `Sync` |
| `Cell<T>`, `RefCell<T>` | if `T: Send` | no | unsynchronised interior mutability (the borrow flag is a plain integer) |
| `Mutex<T>` | if `T: Send` | if `T: Send` | the lock serialises access, which turns `Send` into `Sync` |
| `RwLock<T>` | if `T: Send` | if `T: Send + Sync` | readers hold `&T` *concurrently* |
| `MutexGuard<'_, T>` | no | if `T: Sync` | some OSes require unlocking on the locking thread |
| `*const T`, `*mut T` | no | no | a conservative default: the compiler can't know what they point to or who else uses it |

So `Arc<RefCell<T>>` across threads fails to compile (`RefCell` isn't `Sync`), and the fix is `Arc<Mutex<T>>`. An `Rc` captured by a `thread::spawn` closure gives `` `Rc<i32>` cannot be sent between threads safely ``, and the fix is `Arc`. The single-threaded types aren't "unsafe", they're just cheaper because they skip atomic instructions, and the compiler stops you from using them where that matters.

## Deadlocks and globals

Rust prevents **data races**, not **deadlocks** and not higher-level race conditions (check-then-act bugs across two separate lock acquisitions). The classic deadlock still compiles:

```rust
// thread 1                          // thread 2
let a = acct_a.lock().unwrap();      let b = acct_b.lock().unwrap();
let b = acct_b.lock().unwrap();      let a = acct_a.lock().unwrap(); // 💀 each waits for the other
```

The standard cure is a **global lock order** (e.g. always lock the account with the smaller ID first), or a design with one lock, or channels instead of locks.

For process-wide state, `static mut` is effectively dead (taking a reference to one is denied by default in edition 2024). Use `OnceLock` (initialise once, at runtime, from anywhere) or `LazyLock` (initialise on first access with a closure fixed at the definition):

```rust
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

static CONFIG: OnceLock<String> = OnceLock::new();
static CACHE: LazyLock<Mutex<HashMap<u32, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn main() {
    let env = CONFIG.get_or_init(|| "prod".to_string()); // racing callers: exactly one init runs
    CACHE.lock().unwrap().insert(1, env.clone());
    let cached = CACHE.lock().unwrap().get(&1).cloned();
    println!("{env} {cached:?}");
}
```

## The ecosystem

The standard library gives you primitives. In production you'll often reach for these crates (not runnable here, std only):

```rust
// rayon: data parallelism on a work-stealing pool. Often a one-word change.
use rayon::prelude::*;
let total: u64 = nums.par_iter().map(|n| n * n).sum();
words.par_sort_unstable();

// crossbeam: MPMC channels with select!, epoch-based GC, CachePadded, lock-free queues.
let (tx, rx) = crossbeam_channel::bounded::<Job>(100);
crossbeam_channel::select! {
    recv(rx) -> job => run(job.unwrap()),
    default(Duration::from_millis(10)) => idle(),
}

// parking_lot: smaller, faster, non-poisoning Mutex/RwLock. dashmap: a concurrent HashMap.
// tokio: the de-facto async runtime (I/O, timers, tasks, async channels and locks).
```

## Async/await in five minutes

Threads cost an OS stack (2 MiB by default for threads Rust spawns) and a kernel context switch. Serving 50,000 mostly-idle sockets with 50,000 threads is wasteful. `async` lets one thread juggle many tasks that spend their time *waiting*.

An `async fn` doesn't run when called. It returns a **future**: a compiler-generated state machine (an enum with one variant per `.await` point holding the locals live across it) that implements `Future`. Something must repeatedly call its `poll` method, which runs it until it completes (`Poll::Ready`) or would block (`Poll::Pending`, after registering a *waker* to be called when progress is possible). That something is an **executor**, and std doesn't ship one. Here's the smallest possible one, which also proves futures are lazy:

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn add(a: u32, b: u32) -> u32 {
    println!("  add() is running");
    a + b
}

fn main() {
    let fut = add(2, 3); // nothing printed yet: calling an async fn only builds the state machine
    println!("future created");
    let mut fut = pin!(fut); // poll() takes Pin<&mut Self>
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => println!("ready: {v}"),
        Poll::Pending => println!("pending (a real executor would wait for the waker)"),
    }
}
```

In real code the executor is a runtime such as **tokio**:

```rust
async fn fetch_both() -> Result<(), reqwest::Error> {
    // .await suspends THIS task (not the thread) until the future is ready
    let (a, b) = tokio::join!(reqwest::get("https://a.example"), reqwest::get("https://b.example"));
    let body = a?.text().await?;
    let handle = tokio::spawn(async move { expensive_io(body).await }); // a lightweight task
    handle.await.unwrap();
    let hash = tokio::task::spawn_blocking(|| sha256_of_huge_file()).await.unwrap(); // CPU work off the runtime
    Ok(())
}
// Entry point: put #[tokio::main] on an `async fn main`.
```

**When to use which:** async for I/O-bound concurrency (network servers, many outstanding requests, timeouts and cancellation). Threads (or rayon) for CPU-bound parallelism. They mix: run CPU-heavy work via `spawn_blocking` or rayon from async code.

**`Pin` in one paragraph.** A future's state machine may hold a reference to one of its own fields (a local borrowed across an `.await`). Moving such a struct would leave that reference dangling. `Pin<&mut F>` is a promise that the value won't move again once it has been polled. Most types don't care and implement `Unpin`. You'll meet `Pin` mostly as `Box::pin(fut)` when storing futures in a collection or returning `dyn Future`, and in compiler errors mentioning `Unpin`.

> [!COMPARE]
> **JavaScript:** promises are *eager* (work starts at creation) and run on a built-in event loop. Rust futures are *lazy*: an un-awaited future does nothing (the compiler warns `unused_must_use`), and the event loop is a library you choose.
> **Go:** goroutines are stackful and preemptively scheduled by a runtime baked into every binary; any function can block. Rust futures are stackless (just the size of their state machine, often a few hundred bytes), cooperatively scheduled, and only yield at `.await`. The price is "function colouring": async code calls async code.
> **C#/Python:** the closest relatives (`async`/`await` + `Task`/`asyncio`), but Rust's futures compile to state machines with no heap allocation per `.await`.

> [!WARNING]
> **Never block inside async code.** `std::thread::sleep`, a long CPU loop, or a blocking `std::fs` call parks the runtime's worker thread and stalls every task scheduled on it. Use `tokio::time::sleep`, `tokio::fs`, or `spawn_blocking`. Also, `tokio::spawn` requires a `Send` future: holding an `Rc` or a `std::sync::MutexGuard` across an `.await` makes the whole future `!Send`.

> [!EXPERT]
> * **Why data races can't compile.** A data race needs two threads accessing the same memory, at least one writing, unsynchronised. Safe Rust only mutates through `&mut` (exclusive, so no second thread can even read) or through `&` plus interior mutability. Sharing `&T` across threads requires `T: Sync`, and the only interior-mutable `Sync` types are those that synchronise (`Mutex`, `RwLock`, atomics, `OnceLock`). `thread::spawn`'s `F: Send + 'static` bound closes the loop. All of this is ordinary trait bounds in library code; the compiler has no built-in notion of a thread.
> * **Happens-before.** A `Release` store *synchronizes-with* an `Acquire` load that reads its value, so everything sequenced before the store *happens-before* everything after the load. `Relaxed` creates no such edge. x86's strong (TSO) memory model hides many ordering bugs that surface on ARM (Apple Silicon, Graviton). Test lock-free code with `loom`, which explores interleavings and weak-memory behaviours.
> * **False sharing.** Two hot atomics on the same 64-byte cache line, written by different cores, make the line ping-pong between caches; a "lock-free" counter can then scale *negatively*. Pad with `#[repr(align(64))]` (or crossbeam's `CachePadded`, 128 bytes on some CPUs), or better, keep per-thread counters and sum at the end.
> * **`std::sync::Mutex` vs `parking_lot`.** Since Rust 1.62, std's `Mutex` on Linux is a futex-based `u32` plus a poison flag, no heap allocation, with `const fn new` usable in statics. `parking_lot::Mutex` is 1 byte, has no poisoning (`lock()` returns the guard directly), offers eventual fairness, `try_lock_for`, and optional deadlock detection. The performance gap has mostly closed; pick `parking_lot` for its API, not for folklore speedups.

```quiz
? `let v = vec![1, 2, 3]; let h = std::thread::spawn(|| println!("{}", v.len()));` fails to compile. Why?
- `Vec` is not `Send`
+ The closure borrows `v`, but `spawn` requires `'static`: the thread could outlive `v`
- `println!` can't be called from a spawned thread
- You must call `h.join()` for it to compile
> `Vec<i32>` is perfectly `Send`. The issue is the borrow: add `move` to transfer ownership, or use `thread::scope` so the borrow is provably shorter than `v`'s lifetime.

? Which of these can be shared by several threads to mutate an `i32`?
- `Rc<RefCell<i32>>`
- `Arc<RefCell<i32>>`
+ `Arc<Mutex<i32>>`
- `&mut i32` copied into each thread
> `Rc` isn't `Send` (non-atomic refcount). `RefCell` isn't `Sync` (non-atomic borrow flag), so `Arc<RefCell<_>>` isn't `Send`. You can't have two live `&mut` to the same value. `Mutex` is the `Sync` version of `RefCell`.

? Four threads each run `COUNT.fetch_add(1, Ordering::Relaxed)` 1000 times. After joining them all, `COUNT` is…
- Anything up to 4000, because `Relaxed` may lose updates
+ Exactly 4000
- Undefined behaviour
> Every atomic read-modify-write is indivisible regardless of ordering. `Relaxed` only means no guarantees about *other* memory around it, which a pure counter doesn't need. Joining a thread synchronises with everything it did.

? In Rust, `let f = download(url);` where `download` is an `async fn`, and `f` is never awaited or polled. What happens?
- The download runs in the background, like a JS promise
- The download runs synchronously, blocking the caller
+ Nothing: the future is a lazy state machine and is dropped unpolled
> Futures do no work until polled by an executor (`.await` inside another future, or `block_on`/`tokio::spawn`). The compiler warns that futures must be used.
```

## Your turn

Four exercises: `threads1` parallelises a computation twice (scoped borrows, then `spawn` + `Arc`), `threads2` builds a shared word counter and fixes an `Rc` that tries to cross a thread boundary, `channels1` wires a producer/consumer pipeline with `mpsc`, and `threads3` ★ builds a small thread pool with graceful shutdown, the same design as the one in *The Rust Book*'s final chapter.
