//! # rc1 — Shared mutable state with `Rc<RefCell<T>>`
//!
//! Model a shared `Ledger` observed by multiple `Client` handles on a single
//! thread. Every `Client` clones the `Rc` (cheap pointer copy, not a data copy)
//! and records transactions via `RefCell::borrow_mut`.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Default)]
pub struct Ledger {
    pub entries: Vec<(String, i64)>,
}

#[derive(Clone)]
pub struct Client {
    name: String,
    ledger: Rc<RefCell<Ledger>>,
}

impl Client {
    pub fn new(name: &str, ledger: Rc<RefCell<Ledger>>) -> Self {
        Self {
            name: name.to_string(),
            ledger,
        }
    }

    /// Record `(self.name, amount)` in the shared ledger.
    pub fn record(&self, amount: i64) {
        todo!()
    }

    /// Compute the total across ALL entries in the shared ledger.
    pub fn total(&self) -> i64 {
        todo!()
    }

    /// Return all entries recorded by this client's name (in insertion order).
    pub fn my_amounts(&self) -> Vec<i64> {
        todo!()
    }

    /// Current number of strong `Rc` owners sharing this ledger.
    pub fn owner_count(&self) -> usize {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiple_clients_share_state() {
        let ledger = Rc::new(RefCell::new(Ledger::default()));
        let alice = Client::new("alice", Rc::clone(&ledger));
        let bob = Client::new("bob", Rc::clone(&ledger));
        assert_eq!(alice.owner_count(), 3); // ledger + alice + bob

        alice.record(100);
        bob.record(-30);
        alice.record(25);

        assert_eq!(alice.total(), 95);
        assert_eq!(bob.total(), 95);
        assert_eq!(alice.my_amounts(), vec![100, 25]);
        assert_eq!(bob.my_amounts(), vec![-30]);

        drop(bob);
        assert_eq!(alice.owner_count(), 2);
        assert_eq!(ledger.borrow().entries.len(), 3);
    }
}
