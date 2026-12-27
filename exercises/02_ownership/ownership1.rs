//! # ownership1 — Use after move: pick the right fix
//!
//! This file doesn't compile. Each function below has ONE ownership error
//! (E0382 "use of moved value" or E0507 "cannot move out of index").
//! Read the compiler error, then apply the fix that each doc comment asks for.
//!
//! There are three legitimate ways to fix a use-after-move, and part of the
//! exercise is choosing the right one:
//! - **Borrow** when the code only needs to *read* the value.
//! - **Clone** when two places genuinely need to *own* independent copies.
//! - **Restructure** (reorder, or use an API that hands ownership over) when
//!   the value really should be moved, just at a different point.
//!
//! Don't change any function signature (the helper `is_shouting` is the one
//! exception, see its docs). Leave a short comment next to each fix saying
//! which kind of fix it is and why.

/// Returns `(total byte length of all words, the words joined by single spaces)`.
///
/// ```text
/// stats(vec!["ab".into(), "cde".into()]) == (5, "ab cde".to_string())
/// ```
///
/// Fix: BORROW. The loop only reads each word.
pub fn stats(words: Vec<String>) -> (usize, String) {
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    (total, words.join(" "))
}

/// Helper: is the message "shouting" (has letters, and they're all uppercase)?
///
/// It only *reads* its argument, yet it takes ownership of a `String`. That's
/// the real bug behind the error in `label`. You MAY change this signature.
fn is_shouting(msg: String) -> bool {
    msg.chars().any(char::is_alphabetic) && !msg.chars().any(char::is_lowercase)
}

/// Prefixes shouted messages with `"LOUD: "`, returns other messages unchanged.
///
/// ```text
/// label("HELLO!".into()) == "LOUD: HELLO!"
/// label("hello".into())  == "hello"
/// ```
///
/// Fix: BORROW, by making `is_shouting` take `&str`.
pub fn label(msg: String) -> String {
    if is_shouting(msg) { format!("LOUD: {msg}") } else { msg }
}

/// A bank account that owns its owner's name.
#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub balance: u64,
}

/// Opens a checking and a savings account for the same person.
/// Each `Account` must own its own `String`.
///
/// Fix: CLONE, but only once. One account can take the original `owner`.
pub fn open_accounts(owner: String) -> (Account, Account) {
    let checking = Account { owner, balance: 0 };
    let savings = Account { owner, balance: 100 };
    (checking, savings)
}

/// Appends `entry` to `log` and returns a report like `"logged 5 bytes: hello"`.
///
/// Fix: RESTRUCTURE. Build the report *before* the entry is moved into the log.
/// No clone needed: the `String` should end up in the log, not be duplicated.
pub fn push_and_report(log: &mut Vec<String>, entry: String) -> String {
    log.push(entry);
    format!("logged {} bytes: {entry}", entry.len())
}

/// Takes the first name out of the vector, or `None` if it's empty.
/// We own the vector and don't need it afterwards.
///
/// Fix: RESTRUCTURE. You can't move out of `names[0]` (E0507), but since we own
/// the `Vec` we can ask it to hand an element over, e.g. with `into_iter()`,
/// `swap_remove`, or `remove`. Cloning would allocate for no reason.
pub fn take_first(names: Vec<String>) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let first = names[0];
    Some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_sums_lengths_and_joins() {
        assert_eq!(stats(vec!["ab".into(), "cde".into()]), (5, "ab cde".to_string()));
        assert_eq!(stats(vec!["héllo".into()]), (6, "héllo".to_string()));
        assert_eq!(stats(vec![]), (0, String::new()));
    }

    #[test]
    fn label_marks_shouting_only() {
        assert_eq!(label("HELLO!".into()), "LOUD: HELLO!");
        assert_eq!(label("STOP IT".into()), "LOUD: STOP IT");
        assert_eq!(label("hello".into()), "hello");
        assert_eq!(label("Mixed Case".into()), "Mixed Case");
        assert_eq!(label("123 !!".into()), "123 !!");
        assert_eq!(label(String::new()), "");
    }

    #[test]
    fn label_returns_the_same_buffer_when_unchanged() {
        let msg = String::from("quiet please");
        let ptr = msg.as_ptr();
        let out = label(msg);
        assert_eq!(out.as_ptr(), ptr, "the original String should be moved back out, not copied");
    }

    #[test]
    fn two_accounts_with_independent_owners() {
        let (checking, savings) = open_accounts("Ada".into());
        assert_eq!(checking, Account { owner: "Ada".into(), balance: 0 });
        assert_eq!(savings, Account { owner: "Ada".into(), balance: 100 });
        assert_ne!(checking.owner.as_ptr(), savings.owner.as_ptr(), "each account owns its own buffer");
    }

    #[test]
    fn report_then_push() {
        let mut log = vec!["start".to_string()];
        assert_eq!(push_and_report(&mut log, "hello".into()), "logged 5 bytes: hello");
        assert_eq!(push_and_report(&mut log, "".into()), "logged 0 bytes: ");
        assert_eq!(log, ["start", "hello", ""]);
    }

    #[test]
    fn pushed_entry_is_moved_not_copied() {
        let mut log = Vec::new();
        let entry = String::from("moved");
        let ptr = entry.as_ptr();
        push_and_report(&mut log, entry);
        assert_eq!(log[0].as_ptr(), ptr);
    }

    #[test]
    fn take_first_hands_over_ownership() {
        let names = vec!["Ada".to_string(), "Grace".to_string()];
        let ptr = names[0].as_ptr();
        let first = take_first(names).unwrap();
        assert_eq!(first, "Ada");
        assert_eq!(first.as_ptr(), ptr, "should be the original String, not a clone");
        assert_eq!(take_first(vec![]), None);
    }
}
