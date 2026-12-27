//! # traits4 — Dynamic dispatch, associated types & blanket impls ★
//!
//! Reference solution.

use std::fmt::Display;

pub trait Transformer {
    type Output;
    fn transform(&self, input: &str) -> Self::Output;
}

pub struct WordCount;
pub struct Uppercase;

impl Transformer for WordCount {
    type Output = usize;
    fn transform(&self, input: &str) -> Self::Output {
        input.split_whitespace().count()
    }
}

impl Transformer for Uppercase {
    type Output = String;
    fn transform(&self, input: &str) -> Self::Output {
        input.to_uppercase()
    }
}

pub fn apply_transform<T: Transformer>(t: &T, input: &str) -> T::Output {
    t.transform(input)
}

pub trait Bracketed {
    fn bracketed(&self) -> String;
}

// Blanket impl: applies to every type implementing Display.
impl<T: Display> Bracketed for T {
    fn bracketed(&self) -> String {
        format!("[{self}]")
    }
}

pub trait Plugin {
    fn run(&self, value: i32) -> i32;
}

pub struct AddOne;
pub struct Double;

impl Plugin for AddOne {
    fn run(&self, value: i32) -> i32 {
        value + 1
    }
}

impl Plugin for Double {
    fn run(&self, value: i32) -> i32 {
        value * 2
    }
}

pub fn run_pipeline(plugins: &[Box<dyn Plugin>], initial: i32) -> i32 {
    plugins.iter().fold(initial, |acc, p| p.run(acc))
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
