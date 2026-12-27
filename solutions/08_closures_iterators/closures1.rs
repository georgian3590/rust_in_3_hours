//! # closures1 — Capturing, returning & passing closures
//!
//! Reference solution.

/// `move` copies `n` into the closure. Without it the closure would borrow a
/// parameter that dies when `make_adder` returns.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// `f` and `g` are moved into the returned closure, which owns them.
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

pub fn apply_n<T>(f: impl Fn(T) -> T, n: usize, x: T) -> T {
    (0..n).fold(x, |acc, _| f(acc))
}

/// The closure owns its counter (thanks to `move`) and mutates it, so it is `FnMut`.
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

pub fn pipeline(steps: &[Box<dyn Fn(i32) -> i32>], x: i32) -> i32 {
    steps.iter().fold(x, |acc, step| step(acc))
}

/// `FnMut` is the weakest bound that allows repeated calls. Calling an `FnMut`
/// needs `&mut f`, hence `mut f`.
pub fn repeat<F: FnMut()>(n: usize, mut f: F) {
    for _ in 0..n {
        f();
    }
}

/// `FnOnce` is the weakest bound of all: every closure implements it.
pub fn run_once<F: FnOnce() -> String>(f: F) -> String {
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
