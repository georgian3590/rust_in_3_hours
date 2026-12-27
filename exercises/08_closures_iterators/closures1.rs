//! # closures1 — Capturing, returning & passing closures
//!
//! Two kinds of tasks in this file:
//!
//! 1. Implement `make_adder`, `compose`, `apply_n`, `make_counter` and `pipeline`.
//!    The `|_| todo!()` placeholders are there only so the file compiles. Replace them.
//! 2. **Make it compile:** `repeat` and `run_once` have trait bounds that are too strict
//!    for the closures the tests pass in. Fix the *signatures* (pick the weakest bound
//!    that works) and keep the bodies as simple as possible.
//!
//! Concepts: `impl Fn` return types, `move`, generic `F: Fn` parameters,
//! `Box<dyn Fn>`, and the `Fn` / `FnMut` / `FnOnce` hierarchy.

/// Returns a closure that adds `n` to its argument.
///
/// ```
/// let add5 = make_adder(5);
/// assert_eq!(add5(10), 15);
/// ```
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |_| todo!()
}

/// Returns a closure computing `g(f(x))`.
///
/// ```
/// let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
/// assert_eq!(inc_then_double(3), 8);
/// ```
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    |_| todo!()
}

/// Applies `f` to `x` exactly `n` times: `apply_n(f, 3, x) == f(f(f(x)))`.
/// `apply_n(f, 0, x) == x`.
///
/// ```
/// assert_eq!(apply_n(|s: String| s + "!", 3, String::from("hey")), "hey!!!");
/// ```
pub fn apply_n<T>(f: impl Fn(T) -> T, n: usize, x: T) -> T {
    todo!()
}

/// Returns a closure that yields 1, 2, 3, ... on successive calls.
/// Every counter is independent of the others.
///
/// ```
/// let mut next_id = make_counter();
/// assert_eq!(next_id(), 1);
/// assert_eq!(next_id(), 2);
/// ```
pub fn make_counter() -> impl FnMut() -> u32 {
    || todo!()
}

/// Feeds `x` through every step in order and returns the final value.
/// An empty pipeline returns `x` unchanged.
///
/// ```
/// let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x| x + 1), Box::new(|x| x * 10)];
/// assert_eq!(pipeline(&steps, 4), 50);
/// ```
pub fn pipeline(steps: &[Box<dyn Fn(i32) -> i32>], x: i32) -> i32 {
    todo!()
}

/// Calls `f` exactly `n` times.
///
/// MAKE IT COMPILE: the tests pass a closure that pushes into a `Vec` it captured.
/// That closure is not `Fn`. Which trait is it, and what else must change?
///
/// ```
/// let mut hits = 0;
/// repeat(3, || hits += 1);
/// assert_eq!(hits, 3);
/// ```
pub fn repeat<F: Fn()>(n: usize, f: F) {
    for _ in 0..n {
        f();
    }
}

/// Calls `f` once and returns its result.
///
/// MAKE IT COMPILE: one test passes a closure that gives away (moves out) a `String`
/// it owns. Such a closure can only be called once.
///
/// ```
/// let name = String::from("Ferris");
/// assert_eq!(run_once(move || name + "!"), "Ferris!");
/// ```
pub fn run_once<F: Fn() -> String>(f: F) -> String {
    f()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adder_adds() {
        let add5 = make_adder(5);
        let sub3 = make_adder(-3);
        assert_eq!(add5(10), 15);
        assert_eq!(add5(-5), 0);
        assert_eq!(sub3(3), 0);
    }

    #[test]
    fn adder_outlives_its_argument() {
        let adder = {
            let n = 100;
            make_adder(n)
        };
        assert_eq!(adder(1), 101);
    }

    #[test]
    fn compose_applies_f_then_g() {
        let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
        assert_eq!(inc_then_double(3), 8);
        let double_then_inc = compose(|x: i32| x * 2, |x: i32| x + 1);
        assert_eq!(double_then_inc(3), 7);
    }

    #[test]
    fn compose_can_change_types() {
        let len_is_even = compose(|s: &str| s.len(), |n: usize| n % 2 == 0);
        assert!(len_is_even("ab"));
        assert!(!len_is_even("abc"));
    }

    #[test]
    fn compose_accepts_capturing_closures() {
        let offset = 10;
        let scale = 3;
        let f = compose(move |x: i32| x + offset, move |x: i32| x * scale);
        assert_eq!(f(0), 30);
        assert_eq!(f(f(0)), 120);
    }

    #[test]
    fn apply_n_times() {
        assert_eq!(apply_n(|x: i32| x * 2, 10, 1), 1024);
        assert_eq!(apply_n(|x: i32| x * 2, 0, 7), 7);
        assert_eq!(apply_n(|s: String| s + "!", 3, String::from("hey")), "hey!!!");
        assert_eq!(apply_n(make_adder(5), 4, 0), 20);
    }

    #[test]
    fn counters_count_independently() {
        let mut a = make_counter();
        let mut b = make_counter();
        assert_eq!(a(), 1);
        assert_eq!(a(), 2);
        assert_eq!(a(), 3);
        assert_eq!(b(), 1);
        assert_eq!(a(), 4);
        assert_eq!(b(), 2);
    }

    #[test]
    fn pipeline_runs_steps_in_order() {
        let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![
            Box::new(|x| x + 1),
            Box::new(|x| x * 10),
            Box::new(make_adder(-5)),
        ];
        assert_eq!(pipeline(&steps, 4), 45);
        assert_eq!(pipeline(&steps[1..], 4), 35);
        assert_eq!(pipeline(&[], 4), 4);
    }

    #[test]
    fn repeat_accepts_mutating_closures() {
        let mut hits = Vec::new();
        repeat(3, || hits.push("hit"));
        assert_eq!(hits, ["hit", "hit", "hit"]);
        repeat(0, || hits.push("never"));
        assert_eq!(hits.len(), 3);
    }

    #[test]
    fn repeat_still_accepts_fn_closures() {
        let greeting = String::from("hello");
        repeat(2, || assert_eq!(greeting.len(), 5));
    }

    #[test]
    fn run_once_accepts_consuming_closures() {
        let name = String::from("Ferris");
        assert_eq!(run_once(move || name + "!"), "Ferris!");
    }

    #[test]
    fn run_once_still_accepts_fn_closures() {
        let name = String::from("Corro");
        assert_eq!(run_once(|| name.to_uppercase()), "CORRO");
        assert_eq!(name, "Corro"); // only borrowed
    }
}
