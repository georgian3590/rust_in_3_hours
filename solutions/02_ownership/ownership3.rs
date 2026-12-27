//! # ownership3 — RAII guards & drop order
//!
//! Reference solution.

use std::cell::RefCell;
use std::rc::Rc;

pub type Log = Rc<RefCell<Vec<String>>>;

pub fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

pub fn record(log: &Log, event: String) {
    log.borrow_mut().push(event);
}

pub struct Guard {
    name: String,
    log: Log,
}

impl Guard {
    pub fn new(name: &str, log: &Log) -> Guard {
        record(log, format!("open {name}"));
        Guard { name: name.to_string(), log: Rc::clone(log) }
    }
}

impl Drop for Guard {
    // `drop` gets `&mut self`: the fields are dropped automatically right after.
    fn drop(&mut self) {
        record(&self.log, format!("close {}", self.name));
    }
}

pub fn critical_section(log: &Log) {
    // `let _ = ...` would drop the guard at the semicolon. A named binding
    // (even one starting with `_`) lives until the end of the scope.
    let _lock = Guard::new("lock", log);
    record(log, "work".to_string());
}

pub fn sequence(log: &Log) {
    let a = Guard::new("a", log);
    let _b = Guard::new("b", log);
    drop(a);
    let _c = Guard::new("c", log);
    // End of scope: locals drop in reverse declaration order, so c, then b.
}

// Fields drop in declaration order, so declare `inner` first.
pub struct Nested {
    pub inner: Guard,
    pub outer: Guard,
}

impl Nested {
    pub fn new(log: &Log) -> Nested {
        let outer = Guard::new("outer", log);
        let inner = Guard::new("inner", log);
        Nested { outer, inner }
    }
}

pub struct Transaction {
    name: String,
    log: Log,
    committed: bool,
}

impl Transaction {
    pub fn begin(name: &str, log: &Log) -> Transaction {
        record(log, format!("begin {name}"));
        Transaction { name: name.to_string(), log: Rc::clone(log), committed: false }
    }

    pub fn commit(mut self) {
        record(&self.log, format!("commit {}", self.name));
        self.committed = true;
        // `self` is dropped here; `Drop::drop` sees `committed == true`.
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.committed {
            record(&self.log, format!("rollback {}", self.name));
        }
    }
}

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
