//! # traits4 — Dynamic dispatch, associated types & blanket impls ★
//!
//! Three advanced trait patterns in one exercise:
//! 1. An associated type trait `Transformer` (`type Output;`).
//! 2. A blanket impl `DescribeExt` automatically implemented for EVERY `T: Display`.
//! 3. Comparing dynamic dispatch (`Vec<Box<dyn Plugin>>`) with static dispatch.

use std::fmt::Display;

/// 1. Associated type: each implementor chooses one `Output` type.
pub trait Transformer {
    type Output;
    fn transform(&self, input: &str) -> Self::Output;
}

pub struct WordCount;
pub struct Uppercase;

// TODO: impl Transformer for WordCount (Output = usize)
// TODO: impl Transformer for Uppercase (Output = String)

/// Apply any `Transformer` to `input`.
pub fn apply_transform<T: Transformer>(t: &T, input: &str) -> T::Output {
    todo!()
}

/// 2. Blanket impl: every `T: Display` gets `bracketed(&self) -> String`
///    returning `"[<value>]"`.
pub trait Bracketed {
    fn bracketed(&self) -> String;
}

// TODO: blanket impl `impl<T: Display> Bracketed for T`

/// 3. Dynamic dispatch: a heterogeneous pipeline of `Plugin` trait objects.
pub trait Plugin {
    fn run(&self, value: i32) -> i32;
}

pub struct AddOne;
pub struct Double;

// TODO: impl Plugin for AddOne and Double.

/// Run `initial` sequentially through every plugin in the slice.
pub fn run_pipeline(plugins: &[Box<dyn Plugin>], initial: i32) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn associated_type_transformers() {
        assert_eq!(apply_transform(&WordCount, "one two  three"), 3);
        assert_eq!(apply_transform(&Uppercase, "rust"), "RUST");
    }

    #[test]
    fn blanket_impl_works_for_any_display() {
        assert_eq!(42.bracketed(), "[42]");
        assert_eq!("hello".bracketed(), "[hello]");
        assert_eq!(true.bracketed(), "[true]");
    }

    #[test]
    fn dynamic_plugin_pipeline() {
        let plugins: Vec<Box<dyn Plugin>> = vec![Box::new(AddOne), Box::new(Double), Box::new(AddOne)];
        // (3 + 1) * 2 + 1 = 9
        assert_eq!(run_pipeline(&plugins, 3), 9);
        assert_eq!(run_pipeline(&[], 10), 10);
    }
}
