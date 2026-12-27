//! # structs1 — Structs, constructors & method receivers
//!
//! Reference solution.

/// Newtype wrapper representing money in integer cents (never use f64 for money!).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(pub i64);

#[derive(Debug, PartialEq, Eq)]
pub struct BankAccount {
    owner: String,
    balance: Cents,
}

impl BankAccount {
    pub fn new(owner: &str, initial: Cents) -> Self {
        Self {
            owner: owner.to_string(),
            balance: initial,
        }
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn balance(&self) -> Cents {
        self.balance
    }

    pub fn deposit(&mut self, amount: Cents) {
        if amount.0 > 0 {
            self.balance.0 += amount.0;
        }
    }

    pub fn withdraw(&mut self, amount: Cents) -> bool {
        if amount.0 > 0 && self.balance.0 >= amount.0 {
            self.balance.0 -= amount.0;
            true
        } else {
            false
        }
    }

    pub fn close(self) -> (String, Cents) {
        (self.owner, self.balance)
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
