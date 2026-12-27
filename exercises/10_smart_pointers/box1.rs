//! # box1 — Recursive types with `Box<T>`
//!
//! Build an arithmetic expression tree using `Box<Expr>` so the recursive enum
//! has a finite compile-time size.
//!
//! Implement:
//! - `Expr::eval(&self) -> f64`
//! - `Display for Expr` formatting:
//!   - `Num(n)` -> `"{n}"`
//!   - `Neg(e)` -> `"(-{e})"`
//!   - `Add(a, b)` -> `"({a} + {b})"`
//!   - `Sub(a, b)` -> `"({a} - {b})"`
//!   - `Mul(a, b)` -> `"({a} * {b})"`
//!   - `Div(a, b)` -> `"({a} / {b})"`
//! - `Expr::node_count(&self) -> usize` (total nodes including leaves)

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn num(n: f64) -> Self {
        Self::Num(n)
    }

    pub fn neg(e: Expr) -> Self {
        Self::Neg(Box::new(e))
    }

    pub fn add(a: Expr, b: Expr) -> Self {
        Self::Add(Box::new(a), Box::new(b))
    }

    pub fn sub(a: Expr, b: Expr) -> Self {
        Self::Sub(Box::new(a), Box::new(b))
    }

    pub fn mul(a: Expr, b: Expr) -> Self {
        Self::Mul(Box::new(a), Box::new(b))
    }

    pub fn div(a: Expr, b: Expr) -> Self {
        Self::Div(Box::new(a), Box::new(b))
    }

    pub fn eval(&self) -> f64 {
        todo!()
    }

    pub fn node_count(&self) -> usize {
        todo!()
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_nested_expression() {
        // -((2 + 3) * (10 - 4) / 2) = -15
        let expr = Expr::neg(Expr::div(
            Expr::mul(
                Expr::add(Expr::num(2.0), Expr::num(3.0)),
                Expr::sub(Expr::num(10.0), Expr::num(4.0)),
            ),
            Expr::num(2.0),
        ));
        assert_eq!(expr.eval(), -15.0);
        assert_eq!(expr.node_count(), 10);
    }

    #[test]
    fn displays_fully_parenthesized() {
        let expr = Expr::mul(
            Expr::add(Expr::num(1.0), Expr::num(2.0)),
            Expr::neg(Expr::num(3.0)),
        );
        assert_eq!(expr.to_string(), "((1 + 2) * (-3))");
    }

    #[test]
    fn single_number() {
        let e = Expr::num(42.5);
        assert_eq!(e.eval(), 42.5);
        assert_eq!(e.node_count(), 1);
        assert_eq!(e.to_string(), "42.5");
    }
}
