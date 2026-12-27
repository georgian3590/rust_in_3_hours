//! # box1 — Recursive types with `Box<T>`
//!
//! Reference solution.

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
        match self {
            Expr::Num(n) => *n,
            Expr::Neg(e) => -e.eval(),
            Expr::Add(a, b) => a.eval() + b.eval(),
            Expr::Sub(a, b) => a.eval() - b.eval(),
            Expr::Mul(a, b) => a.eval() * b.eval(),
            Expr::Div(a, b) => a.eval() / b.eval(),
        }
    }

    pub fn node_count(&self) -> usize {
        match self {
            Expr::Num(_) => 1,
            Expr::Neg(e) => 1 + e.node_count(),
            Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::Div(a, b) => {
                1 + a.node_count() + b.node_count()
            }
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Neg(e) => write!(f, "(-{e})"),
            Expr::Add(a, b) => write!(f, "({a} + {b})"),
            Expr::Sub(a, b) => write!(f, "({a} - {b})"),
            Expr::Mul(a, b) => write!(f, "({a} * {b})"),
            Expr::Div(a, b) => write!(f, "({a} / {b})"),
        }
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
