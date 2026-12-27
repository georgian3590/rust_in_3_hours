//! # ownership1 — Use after move: pick the right fix
//!
//! Reference solution.

pub fn stats(words: Vec<String>) -> (usize, String) {
    let mut total = 0;
    // BORROW: `for w in &words` iterates over `&String`s; `words` stays owned here.
    for w in &words {
        total += w.len();
    }
    (total, words.join(" "))
}

// BORROW: a read-only helper should take `&str`. Callers with a `String` pass `&s`
// (deref coercion turns `&String` into `&str`), and string literals work too.
fn is_shouting(msg: &str) -> bool {
    msg.chars().any(char::is_alphabetic) && !msg.chars().any(char::is_lowercase)
}

pub fn label(msg: String) -> String {
    if is_shouting(&msg) { format!("LOUD: {msg}") } else { msg }
}

#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub balance: u64,
}

pub fn open_accounts(owner: String) -> (Account, Account) {
    // CLONE: two owners genuinely need two buffers. Clone once, move the original
    // into the last use.
    let checking = Account { owner: owner.clone(), balance: 0 };
    let savings = Account { owner, balance: 100 };
    (checking, savings)
}

pub fn push_and_report(log: &mut Vec<String>, entry: String) -> String {
    // RESTRUCTURE: use the value first, move it last.
    let report = format!("logged {} bytes: {entry}", entry.len());
    log.push(entry);
    report
}

pub fn take_first(names: Vec<String>) -> Option<String> {
    // RESTRUCTURE: consume the Vec and take its first element by value.
    // (Alternatives: `let mut names = names; names.swap_remove(0)` after the
    // emptiness check. `swap_remove` is O(1), `remove(0)` is O(n).)
    names.into_iter().next()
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
