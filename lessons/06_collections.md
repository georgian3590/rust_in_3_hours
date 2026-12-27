<!-- minutes: 12 -->
# Collections & strings

`std::collections` is small and sharp: one growable array, one deque, two maps, two sets, a heap and a linked list you'll never use. The interesting part isn't the API (it looks like what you know), it's how ownership shapes it: who owns the elements, when a borrow blocks a mutation, and why strings refuse to be indexed.

## Vec\<T\>: the default collection

A `Vec<T>` is three words on the stack (pointer, length, capacity) and a contiguous heap buffer. It's `std::vector`, `ArrayList` and Go's slice, minus the aliasing surprises.

```rust
fn main() {
    let mut v: Vec<i32> = Vec::with_capacity(8); // one allocation up front
    v.extend([5, 3, 8, 3, 1]);
    v.push(9);
    let last = v.pop();                    // Option<i32>: Some(9)
    let mid: &[i32] = &v[1..3];            // slicing borrows: [3, 8]
    println!("{last:?} {mid:?} first={:?} get(99)={:?}", v.first(), v.get(99));

    v.retain(|&x| x != 1);                 // keep matching elements, in place
    v.sort();                              // stable merge sort: [3, 3, 5, 8]
    v.dedup();                             // removes CONSECUTIVE duplicates: [3, 5, 8]
    println!("{v:?} {:?}", v.binary_search(&5)); // Ok(1); Err(i) gives the insertion point

    let mut words = vec!["pear", "fig", "banana"];
    words.sort_by_key(|w| w.len());        // also: sort_by(|a, b| b.cmp(a)), sort_unstable
    let drained: Vec<&str> = words.drain(..1).collect(); // remove a range, yielding the items
    println!("{words:?} {drained:?}");

    let xs = [1, 2, 3, 4, 5];
    let sums: Vec<i32> = xs.windows(2).map(|w| w[0] + w[1]).collect(); // overlapping
    let rows: Vec<&[i32]> = xs.chunks(2).collect();                    // [1,2] [3,4] [5]
    println!("{sums:?} {rows:?}");
}
```

Most of these are actually methods on the slice `[T]`, which `Vec<T>` derefs to. So `sort`, `binary_search`, `windows` and `chunks` also work on arrays and `&mut [T]` sub-slices. Write functions that take `&[T]` or `&mut [T]`, not `&Vec<T>`.

> [!WARNING]
> **You can't mutate a `Vec` while iterating over it.** `for x in &v { v.push(*x) }` is a compile error (E0502): `push` may reallocate and leave the iterator dangling, the classic C++ iterator invalidation bug. Collect what you need first, then `extend`; or use `retain`/`drain`/index loops, which are designed for in-place edits.

`sort` is stable and allocates a buffer; `sort_unstable` is in-place and usually faster. Use unstable for primitives and whenever equal elements are indistinguishable. Floats don't implement `Ord` (`NaN`), so use `v.sort_by(|a, b| a.total_cmp(b))`.

## String vs &str

| | `String` | `&str` |
|---|---|---|
| What | owned, growable, heap-allocated | borrowed view: pointer + length |
| Like | `std::string`, `StringBuilder` | `std::string_view`, a Go string |
| Get one | `String::from("x")`, `"x".to_string()`, `format!` | literals, `&s`, `&s[a..b]` |
| Use for | struct fields, return values you build | function parameters |

Both are **guaranteed valid UTF-8**. That single rule explains everything surprising about Rust strings:

```rust
fn main() {
    let s = String::from("héllo 🦀");
    println!("{} bytes, {} chars", s.len(), s.chars().count()); // 11 bytes, 7 chars

    // let c = s[0];          // ❌ doesn't compile: index a byte or a char? Rust won't guess
    let first = s.chars().next();          // Some('h')
    let third = s.chars().nth(2);          // Some('l'): O(n), UTF-8 is variable-width
    let bytes = s.as_bytes()[1];           // 0xC3: first byte of 'é'
    let head = &s[0..3];                   // "hé": byte range, must land on char boundaries
    println!("{first:?} {third:?} {bytes:#x} {head}");

    for (i, c) in s.char_indices().filter(|(_, c)| !c.is_ascii()) {
        println!("non-ASCII {c:?} at byte {i}, {} bytes long", c.len_utf8());
    }
}
```

> [!WARNING]
> **Slicing is by byte offset and panics if it splits a character.** `&"héllo"[0..2]` panics at runtime: "byte index 2 is not a char boundary". Find boundaries with `char_indices()`, check with `s.is_char_boundary(i)`, or use `s.get(0..2)`, which returns `None` instead of panicking.

Three levels exist: **bytes** (`as_bytes()`, `len()`), **chars** (Unicode scalar values, `chars()`), and **grapheme clusters** (what users call "a character": `"é"` may be `e` + combining accent U+0301, and a family emoji is 7 chars). std stops at chars; use the `unicode-segmentation` crate for graphemes. Case mapping is also not 1:1: `'ß'.to_uppercase()` yields `"SS"`, which is why it returns an iterator.

### Building strings

```rust
fn main() {
    let mut s = String::with_capacity(32);
    s.push_str("hello");
    s.push(',');
    s += " world";                            // String + &str (consumes the left side)
    let t = format!("{s}! {} {}", 4, 2.0);    // the go-to for anything non-trivial
    let csv = ["a", "b", "c"].join(",");      // "a,b,c"
    let glued = ["ab", "cd"].concat();        // "abcd"
    let owned: Vec<String> = "x y  z".split_whitespace().map(String::from).collect();
    println!("{t} | {csv} | {glued} | {owned:?}");
}
```

For parameters, take `&str`: a `&String` auto-derefs to it, so callers can pass either. Take `String` only when you'll store it, so the caller can move instead of you cloning.

## HashMap & the entry API

```rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;   // one hash lookup, insert-or-update
    }

    let mut by_len: HashMap<usize, Vec<&str>> = HashMap::new();
    for w in text.split_whitespace() {
        by_len.entry(w.len()).or_default().push(w); // or_default: Vec::new()
    }

    let mut stock: HashMap<String, u32> = HashMap::from([("apple".to_string(), 3)]);
    stock.entry("apple".into()).and_modify(|n| *n += 10).or_insert(1);
    println!("{:?} {:?}", stock.get("apple"), stock.get("kiwi")); // lookup with &str!

    // Iteration order is unspecified (and differs per run). Sort for output:
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{pairs:?} {}", by_len[&3].len());
}
```

`entry()` returns an `Entry` enum (occupied or vacant) holding a mutable borrow of the map, which is how it does insert-or-update with a single hash computation and no `if contains_key { get_mut } else { insert }` dance.

The map **owns** its keys and values: `insert(k, v)` moves them in. Yet `stock.get("apple")` works on a `HashMap<String, _>` without allocating a `String`, thanks to the `Borrow` trait (see the expert box). `map[&key]` panics on a missing key; `get` returns an `Option`.

> [!COMPARE]
> Python's `dict` and JS's `Map` preserve insertion order; Rust's `HashMap` (like Go's map) deliberately doesn't. If you need order, use `BTreeMap` (sorted by key) or the `indexmap` crate (insertion order). Never write tests that depend on `HashMap` iteration order.

## The rest of the toolbox

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashSet, VecDeque};

fn main() {
    let a: HashSet<char> = "hello".chars().collect();
    let b: HashSet<char> = "world".chars().collect();
    let mut common: Vec<_> = a.intersection(&b).collect(); // also union, difference
    common.sort();

    let mut scores = BTreeMap::new();                 // sorted by key, O(log n)
    scores.insert("carol", 7);
    scores.insert("alice", 9);
    let first = scores.iter().next();                 // Some(("alice", 9))
    let range: Vec<_> = scores.range("b".."d").collect();

    let mut q = VecDeque::from([2, 3]);               // ring buffer: O(1) at both ends
    q.push_front(1);
    q.push_back(4);

    let mut heap = BinaryHeap::from([5, 1, 8]);       // max-heap
    let top = heap.pop();                             // Some(8)
    let mut min_heap = BinaryHeap::new();             // min-heap via Reverse
    min_heap.extend([5, 1, 8].map(Reverse));
    let Some(Reverse(smallest)) = min_heap.pop() else { return };

    println!("{common:?} {first:?} {range:?} {q:?} {top:?} {smallest}");
}
```

### Which collection?

| Need | Use | Notes |
|---|---|---|
| A list, a stack, a buffer | `Vec<T>` | the default; cache-friendly |
| Queue / push and pop at both ends | `VecDeque<T>` | ring buffer |
| Key → value, fast lookup | `HashMap<K, V>` | `K: Eq + Hash`; random order |
| Key → value, sorted / range queries | `BTreeMap<K, V>` | `K: Ord`; deterministic iteration |
| Membership, dedup | `HashSet<T>` / `BTreeSet<T>` | a map with `()` values |
| Repeatedly take the max (or min) | `BinaryHeap<T>` | wrap in `Reverse` for min |
| Fixed size known at compile time | `[T; N]` | stack-allocated |
| Linked list | `LinkedList<T>` | almost never: `Vec`/`VecDeque` win on real hardware |

```quiz
? `let s = "née"; let x = &s[0..2];`, what happens?
- `x == "né"`
- `x == "ne"`
+ It panics at runtime: byte 2 is inside the 2-byte `é`
- It doesn't compile
> String slicing uses byte offsets. `n` is 1 byte and `é` is 2 (bytes 1..3), so index 2 is not a char boundary and the slice panics. `s.get(0..2)` would return `None` instead.

? You call `v.dedup()` on `vec![1, 2, 1, 2, 2]`. The result is…
- `[1, 2]`
+ `[1, 2, 1, 2]`
- `[2, 1]`
> `dedup` only removes **consecutive** duplicates (like Unix `uniq`). Sort first, or track seen items in a `HashSet` (with `retain`) to keep the first occurrence of each value.
```

> [!EXPERT]
> * **Growth strategy.** `Vec` doubles its capacity when full (starting from a small minimum such as 4 for small elements), so `push` is amortized O(1): n pushes copy at most ~2n elements in total. Reallocation moves the buffer, which is exactly why outstanding `&T`s into it must not exist, and the borrow checker enforces that. Use `with_capacity`/`reserve` when you know the size; `shrink_to_fit` gives memory back.
> * **SipHash & HashDoS.** The default hasher is SipHash-1-3 with a per-process random key, so attackers can't craft keys that all collide and turn your map into an O(n²) list. That safety costs speed on small keys. For trusted data, swap in a faster hasher: `HashMap<K, V, BuildHasherDefault<FxHasher>>` (or `ahash`/`foldhash`); the hasher is a type parameter, so it costs nothing at runtime.
> * **`Borrow` is why `get("str")` works.** The signature is `fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V> where K: Borrow<Q>, Q: Hash + Eq`. `String: Borrow<str>` and the contract requires that `Hash`/`Eq` agree between the owned and borrowed forms, so hashing the `&str` finds the `String` key. Same for `Vec<T>`/`[T]` and `PathBuf`/`Path`.
> * **Small strings.** `String` always heap-allocates (even for 3 bytes) and is 24 bytes on the stack. For many short strings, crates like `smol_str`, `compact_str` (inline up to 24 bytes) or interning (`u32` ids) cut allocations dramatically. `Box<str>` (16 bytes, no capacity) is a cheap immutable alternative.

## Your turn

Three exercises: `vecs1` (in-place edits, chunking, top-k, plus one borrow error to fix), `strings1` (UTF-8 correct string processing with non-ASCII test data), and `hashmaps1` (entry API patterns with deterministic, sorted output).
