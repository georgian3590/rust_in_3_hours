//! # structs1 — Structs, constructors & method receivers
//!
//! Define a `BankAccount` struct and implement its methods.
//! Notice the three receiver kinds:
//! - `&self` (read-only borrow)
//! - `&mut self` (exclusive borrow for mutation)
//! - `self` (consumes ownership — closes the account and returns the final balance!)
//!
//! Also derive `Debug` and `PartialEq`, and add a `newtype` `Cents(i64)`!
//!
//! Check the tests below for the exact public API.

/// Newtype wrapper representing money in integer cents (never use f64 for money!).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(pub i64);

#[derive(Debug, PartialEq, Eq)]
pub struct BankAccount {
    owner: String,
    balance: Cents,
}

impl BankAccount {
    /// Create a new account with the given owner name and starting balance.
    pub fn new(owner: &str, initial: Cents) -> Self {
        todo!()
    }

    /// Borrow the owner's name.
    pub fn owner(&self) -> &str {
        todo!()
    }

    /// Return the current balance.
    pub fn balance(&self) -> Cents {
        todo!()
    }

    /// Deposit `amount`. Ignore non-positive amounts (balance unchanged).
    pub fn deposit(&mut self, amount: Cents) {
        todo!()
    }

    /// Withdraw `amount` if positive and `balance >= amount`.
    /// Returns `true` if the withdrawal succeeded, `false` otherwise.
    pub fn withdraw(&mut self, amount: Cents) -> bool {
        todo!()
    }

    /// Close the account (consuming `self`) and return `(owner, final_balance)`.
    /// After calling this, the compiler forbids using the account again!
    pub fn close(self) -> (String, Cents) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_and_getters() {
        let acct = BankAccount::new("Ada", Cents(1000));
        assert_eq!(acct.owner(), "Ada");
        assert_eq!(acct.balance(), Cents(1000));
    }

    #[test]
    fn deposit_ignores_non_positive() {
        let mut acct = BankAccount::new("Ada", Cents(500));
        acct.deposit(Cents(250));
        assert_eq!(acct.balance(), Cents(750));
        acct.deposit(Cents(0));
        acct.deposit(Cents(-100));
        assert_eq!(acct.balance(), Cents(750));
    }

    #[test]
    fn withdraw_checks_funds_and_sign() {
        let mut acct = BankAccount::new("Grace", Cents(500));
        assert!(!acct.withdraw(Cents(0)));
        assert!(!acct.withdraw(Cents(-50)));
        assert!(!acct.withdraw(Cents(501)));
        assert_eq!(acct.balance(), Cents(500));

        assert!(acct.withdraw(Cents(500)));
        assert_eq!(acct.balance(), Cents(0));
    }

    #[test]
    fn close_consumes_account() {
        let mut acct = BankAccount::new("Linus", Cents(100));
        acct.deposit(Cents(42));
        let (owner, final_bal) = acct.close();
        assert_eq!(owner, "Linus");
        assert_eq!(final_bal, Cents(142));
    }
}
