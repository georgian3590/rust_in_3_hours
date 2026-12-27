//! # ownership3 — RAII guards & drop order
//!
//! Build "guard" types whose destructors record events, then control *when*
//! those destructors run. Tasks, in order:
//!
//! 1. `impl Drop for Guard` so that dropping a guard records `"close <name>"`.
//! 2. Fix `critical_section`: the lock guard is released too early.
//! 3. Implement `sequence` to produce an exact event order.
//! 4. Fix the declaration of `Nested` so its guards close like a stack.
//! 5. Implement `Transaction::commit` and `impl Drop for Transaction`
//!    (roll back automatically unless committed).
//!
//! About `Log`: guards and tests need to share one growable list of events.
//! `Rc` gives shared ownership and `RefCell` allows mutation through a shared
//! handle. Both are covered in lesson 10. For now, just use the provided
//! `record(&log, text)` helper and `Rc::clone(log)`.

use std::cell::RefCell;
use std::rc::Rc;

/// A shared, growable list of events.
pub type Log = Rc<RefCell<Vec<String>>>;

/// Creates an empty log. (Provided.)
pub fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

/// Appends one event to the log. (Provided.)
pub fn record(log: &Log, event: String) {
    log.borrow_mut().push(event);
}

/// A scope guard: records `"open <name>"` when created and should record
/// `"close <name>"` when dropped.
pub struct Guard {
    name: String,
    log: Log,
}

impl Guard {
    /// Records `"open <name>"` and returns the guard. (Provided.)
    pub fn new(name: &str, log: &Log) -> Guard {
        record(log, format!("open {name}"));
        Guard { name: name.to_string(), log: Rc::clone(log) }
    }
}

// TODO 1: implement `Drop` for `Guard`. It should record "close <name>".
//
// impl Drop for Guard {
//     fn drop(&mut self) { ... }
// }

/// Should record exactly: `["open lock", "work", "close lock"]`.
///
/// TODO 2: it doesn't. Find out why (see the lesson's Expert box) and fix it
/// with a one-line change.
pub fn critical_section(log: &Log) {
    let _ = Guard::new("lock", log);
    record(log, "work".to_string());
}

/// Create three guards named "a", "b" and "c", **in that order**, so that the
/// log reads exactly:
///
/// ```text
/// open a, open b, close a, open c, close c, close b
/// ```
///
/// TODO 3: use only `Guard::new`, `drop(...)`, and the normal end-of-scope
/// drop order. Don't call `record` yourself.
pub fn sequence(log: &Log) {
    todo!()
}

/// Two guards owned by one struct. `Nested::new` opens "outer" first and
/// "inner" second. When a `Nested` is dropped, the guards must close like a
/// stack: "inner" first, then "outer".
///
/// TODO 4: right now they close in the wrong order. Fix it by changing the
/// struct *declaration*, not `new`. (Rule: fields drop in declaration order.)
pub struct Nested {
    pub outer: Guard,
    pub inner: Guard,
}

impl Nested {
    /// (Provided.)
    pub fn new(log: &Log) -> Nested {
        let outer = Guard::new("outer", log);
        let inner = Guard::new("inner", log);
        Nested { outer, inner }
    }
}

/// A transaction that rolls back automatically unless it is committed.
///
/// - `begin` records `"begin <name>"`.
/// - `commit` records `"commit <name>"` and consumes the transaction.
/// - Dropping an uncommitted transaction records `"rollback <name>"`.
///   Dropping a committed one records nothing more.
pub struct Transaction {
    name: String,
    log: Log,
    committed: bool,
}

impl Transaction {
    /// (Provided.)
    pub fn begin(name: &str, log: &Log) -> Transaction {
        record(log, format!("begin {name}"));
        Transaction { name: name.to_string(), log: Rc::clone(log), committed: false }
    }

    /// TODO 5a: record the commit. Because `commit` takes `self` by value, the
    /// transaction is dropped when this method returns, so make sure that drop
    /// doesn't *also* roll back. (Note: you can't move fields out of a type
    /// that implements `Drop`, but you can still set them.)
    pub fn commit(mut self) {
        todo!()
    }
}

// TODO 5b: implement `Drop` for `Transaction`.

/// (Provided.) Runs each step in order. On the first failing step it returns
/// early, and RAII rolls the transaction back. No cleanup code needed.
pub fn run_steps(log: &Log, steps: &[bool]) -> bool {
    let tx = Transaction::begin("batch", log);
    for (i, &ok) in steps.iter().enumerate() {
        if !ok {
            record(log, format!("step {i} failed"));
            return false;
        }
        record(log, format!("step {i} ok"));
    }
    tx.commit();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(log: &Log) -> Vec<String> {
        log.borrow().clone()
    }

    #[test]
    fn guard_closes_at_end_of_scope() {
        let log = new_log();
        {
            let _g = Guard::new("g", &log);
            assert_eq!(events(&log), ["open g"]);
        }
        assert_eq!(events(&log), ["open g", "close g"]);
    }

    #[test]
    fn locals_drop_in_reverse_declaration_order() {
        let log = new_log();
        {
            let _a = Guard::new("a", &log);
            let _b = Guard::new("b", &log);
        }
        assert_eq!(events(&log), ["open a", "open b", "close b", "close a"]);
    }

    #[test]
    fn moving_a_guard_moves_the_responsibility() {
        let log = new_log();
        let g = Guard::new("g", &log);
        let moved = g; // a move runs no code: nothing is recorded
        assert_eq!(events(&log), ["open g"]);
        drop(moved);
        assert_eq!(events(&log), ["open g", "close g"]);
    }

    #[test]
    fn conditional_moves_still_drop_exactly_once() {
        for early in [true, false] {
            let log = new_log();
            {
                let g = Guard::new("g", &log);
                if early {
                    drop(g); // conditional move: the compiler adds a drop flag
                }
                record(&log, "middle".to_string());
            }
            let expected: &[&str] = if early {
                &["open g", "close g", "middle"]
            } else {
                &["open g", "middle", "close g"]
            };
            assert_eq!(events(&log), expected);
        }
    }

    #[test]
    fn vec_elements_drop_front_to_back() {
        let log = new_log();
        let guards = vec![Guard::new("x", &log), Guard::new("y", &log), Guard::new("z", &log)];
        drop(guards);
        assert_eq!(events(&log), ["open x", "open y", "open z", "close x", "close y", "close z"]);
    }

    #[test]
    fn critical_section_holds_the_lock_during_work() {
        let log = new_log();
        critical_section(&log);
        assert_eq!(events(&log), ["open lock", "work", "close lock"]);
    }

    #[test]
    fn sequence_produces_the_exact_order() {
        let log = new_log();
        sequence(&log);
        assert_eq!(events(&log), ["open a", "open b", "close a", "open c", "close c", "close b"]);
    }

    #[test]
    fn nested_closes_like_a_stack() {
        let log = new_log();
        let n = Nested::new(&log);
        assert_eq!(events(&log), ["open outer", "open inner"]);
        drop(n);
        assert_eq!(events(&log), ["open outer", "open inner", "close inner", "close outer"]);
    }

    #[test]
    fn uncommitted_transaction_rolls_back() {
        let log = new_log();
        {
            let _tx = Transaction::begin("t1", &log);
        }
        assert_eq!(events(&log), ["begin t1", "rollback t1"]);
    }

    #[test]
    fn committed_transaction_does_not_roll_back() {
        let log = new_log();
        let tx = Transaction::begin("t2", &log);
        tx.commit();
        assert_eq!(events(&log), ["begin t2", "commit t2"]);
    }

    #[test]
    fn early_return_rolls_back_automatically() {
        let log = new_log();
        assert!(!run_steps(&log, &[true, false, true]));
        assert_eq!(events(&log), ["begin batch", "step 0 ok", "step 1 failed", "rollback batch"]);
    }

    #[test]
    fn all_steps_ok_commits() {
        let log = new_log();
        assert!(run_steps(&log, &[true, true]));
        assert_eq!(events(&log), ["begin batch", "step 0 ok", "step 1 ok", "commit batch"]);
        let log = new_log();
        assert!(run_steps(&log, &[]));
        assert_eq!(events(&log), ["begin batch", "commit batch"]);
    }
}
