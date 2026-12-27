//! # macros1 — Declarative macros with `macro_rules!`
//!
//! Write three declarative macros:
//! 1. `hashmap! { k => v, ... }` supporting empty maps and an optional trailing comma.
//! 2. `max!(a, b, ...)` — variadic maximum using recursion (works for 1+ args).
//! 3. `newtype_display!(Name, Inner)` — generates `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Name(pub Inner);`
//!    and implements `std::fmt::Display` by delegating to `self.0`.

use std::collections::HashMap;
use std::fmt;

#[macro_export]
macro_rules! hashmap {
    // TODO: match empty or comma-separated `k => v` pairs with optional trailing comma
    ($($todo:tt)*) => {{
        let _map: HashMap<(), ()> = HashMap::new();
        todo!("implement hashmap! macro")
    }};
}

#[macro_export]
macro_rules! max {
    // TODO: base case `($x:expr)` and recursive case `($x:expr, $($rest:expr),+)`
    ($($todo:tt)*) => {
        todo!("implement max! macro")
    };
}

#[macro_export]
macro_rules! newtype_display {
    ($name:ident, $inner:ty) => {
        // TODO: define tuple struct + Display impl
    };
}

newtype_display!(UserId, u64);
newtype_display!(Port, u16);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashmap_macro_works() {
        let empty: HashMap<&str, i32> = hashmap! {};
        assert!(empty.is_empty());

        let m = hashmap! {
            "a" => 1,
            "b" => 2,
            "c" => 3,
        };
        assert_eq!(m.len(), 3);
        assert_eq!(m["b"], 2);

        let no_trailing = hashmap! { 1 => "one", 2 => "two" };
        assert_eq!(no_trailing[&1], "one");
    }

    #[test]
    fn max_macro_recursive() {
        assert_eq!(max!(42), 42);
        assert_eq!(max!(3, 7), 7);
        assert_eq!(max!(1, 9, 3, 12, 4), 12);
        assert_eq!(max!(-5, -2, -10), -2);
    }

    #[test]
    fn newtype_display_macro() {
        let id = UserId(101);
        let p = Port(8080);
        assert_eq!(id.to_string(), "101");
        assert_eq!(p.to_string(), "8080");
        assert_eq!(id.0, 101);
        assert_eq!(id, UserId(101));
    }
}
