//! # capstone3 — Evaluator, environment & ★ pretty-printer
//!
//! Reference solution.

use std::collections::HashMap;
use std::fmt;

// ============================================================================
// PROVIDED: you don't need to edit this (lexer from capstone1)
// ============================================================================

/// A lexical token.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Num(f64),
    Ident(String),
    Let,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Eq,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sym = match self {
            Token::Num(n) => return write!(f, "number {n}"),
            Token::Ident(name) => return write!(f, "identifier '{name}'"),
            Token::Let => "let",
            Token::Plus => "+",
            Token::Minus => "-",
            Token::Star => "*",
            Token::Slash => "/",
            Token::Percent => "%",
            Token::Caret => "^",
            Token::LParen => "(",
            Token::RParen => ")",
            Token::Comma => ",",
            Token::Eq => "=",
        };
        write!(f, "'{sym}'")
    }
}

/// A lexing failure. `pos` is a byte offset into the source.
#[derive(Debug, Clone, PartialEq)]
pub enum LexError {
    UnexpectedChar { ch: char, pos: usize },
    BadNumber { text: String, pos: usize },
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LexError::UnexpectedChar { ch, pos } => {
                write!(f, "unexpected character '{ch}' at position {pos}")
            }
            LexError::BadNumber { text, pos } => {
                write!(f, "invalid number '{text}' at position {pos}")
            }
        }
    }
}

/// Turn source text into tokens.
pub fn tokenize(src: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let mut chars = src.char_indices().peekable();

    while let Some((pos, ch)) = chars.next() {
        let token = match ch {
            c if c.is_whitespace() => continue,
            '0'..='9' => {
                let mut end = pos + 1;
                while let Some((i, _)) = chars.next_if(|&(_, c)| c.is_ascii_digit() || c == '.') {
                    end = i + 1;
                }
                let text = &src[pos..end];
                let n = text.parse().map_err(|_| LexError::BadNumber {
                    text: text.to_string(),
                    pos,
                })?;
                Token::Num(n)
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut end = pos + 1;
                while let Some((i, _)) =
                    chars.next_if(|&(_, c)| c.is_ascii_alphanumeric() || c == '_')
                {
                    end = i + 1;
                }
                match &src[pos..end] {
                    "let" => Token::Let,
                    word => Token::Ident(word.to_string()),
                }
            }
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '^' => Token::Caret,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            '=' => Token::Eq,
            _ => return Err(LexError::UnexpectedChar { ch, pos }),
        };
        tokens.push(token);
    }
    Ok(tokens)
}

// ============================================================================
// PROVIDED: AST (with helper methods for the pretty-printer)
// ============================================================================

/// A binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}

impl BinOp {
    /// The operator as written in source: `"+"`, `"^"`, ...
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::Pow => "^",
        }
    }

    /// Precedence level: `+ -` → 1, `* / %` → 2, `^` → 4.
    /// (Unary minus sits at 3 and atoms at 5; see `Expr::precedence`.)
    pub fn precedence(self) -> u8 {
        match self {
            BinOp::Add | BinOp::Sub => 1,
            BinOp::Mul | BinOp::Div | BinOp::Rem => 2,
            BinOp::Pow => 4,
        }
    }

    /// Only `^` groups to the right: `2 ^ 3 ^ 2` is `2 ^ (3 ^ 2)`.
    pub fn is_right_assoc(self) -> bool {
        self == BinOp::Pow
    }
}

/// An expression tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Var(String),
    /// Unary minus.
    Neg(Box<Expr>),
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// A function call such as `max(a, b)`.
    Call {
        name: String,
        args: Vec<Expr>,
    },
}

impl Expr {
    /// How tightly this node holds together: binary ops use their operator's
    /// level, unary minus is 3, numbers / variables / calls are atoms (5).
    pub fn precedence(&self) -> u8 {
        match self {
            Expr::Binary { op, .. } => op.precedence(),
            Expr::Neg(_) => 3,
            Expr::Num(_) | Expr::Var(_) | Expr::Call { .. } => 5,
        }
    }
}

/// A complete input line.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let { name: String, value: Expr },
    Expr(Expr),
}

// ============================================================================
// PROVIDED: parser from capstone2
// ============================================================================

/// A parsing failure.
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    UnexpectedToken {
        found: Token,
        expected: &'static str,
    },
    UnexpectedEnd {
        expected: &'static str,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken { found, expected } => {
                write!(f, "expected {expected}, found {found}")
            }
            ParseError::UnexpectedEnd { expected } => {
                write!(f, "expected {expected}, found end of input")
            }
        }
    }
}

const PREFIX_BP: u8 = 5;

fn infix_binding_power(tok: &Token) -> Option<(BinOp, u8, u8)> {
    let bp = match tok {
        Token::Plus => (BinOp::Add, 1, 2),
        Token::Minus => (BinOp::Sub, 1, 2),
        Token::Star => (BinOp::Mul, 3, 4),
        Token::Slash => (BinOp::Div, 3, 4),
        Token::Percent => (BinOp::Rem, 3, 4),
        Token::Caret => (BinOp::Pow, 6, 5),
        _ => return None,
    };
    Some(bp)
}

/// A recursive-descent parser with precedence climbing.
pub struct Parser {
    tokens: std::iter::Peekable<std::vec::IntoIter<Token>>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens: tokens.into_iter().peekable(),
        }
    }

    fn eat(&mut self, tok: &Token) -> bool {
        self.tokens.next_if_eq(tok).is_some()
    }

    fn expect(&mut self, want: &Token, expected: &'static str) -> Result<(), ParseError> {
        match self.tokens.next() {
            Some(tok) if tok == *want => Ok(()),
            Some(found) => Err(ParseError::UnexpectedToken { found, expected }),
            None => Err(ParseError::UnexpectedEnd { expected }),
        }
    }

    pub fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        let stmt = if self.eat(&Token::Let) {
            let name = match self.tokens.next() {
                Some(Token::Ident(name)) => name,
                Some(found) => {
                    return Err(ParseError::UnexpectedToken {
                        found,
                        expected: "variable name",
                    });
                }
                None => {
                    return Err(ParseError::UnexpectedEnd {
                        expected: "variable name",
                    });
                }
            };
            self.expect(&Token::Eq, "'='")?;
            let value = self.parse_expr(0)?;
            Stmt::Let { name, value }
        } else {
            Stmt::Expr(self.parse_expr(0)?)
        };
        match self.tokens.next() {
            None => Ok(stmt),
            Some(found) => Err(ParseError::UnexpectedToken {
                found,
                expected: "end of input",
            }),
        }
    }

    fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_prefix()?;
        while let Some((op, l_bp, r_bp)) = self.tokens.peek().and_then(infix_binding_power) {
            if l_bp < min_bp {
                break;
            }
            self.tokens.next();
            let rhs = self.parse_expr(r_bp)?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<Expr, ParseError> {
        match self.tokens.next() {
            Some(Token::Num(n)) => Ok(Expr::Num(n)),
            Some(Token::Ident(name)) => {
                if !self.eat(&Token::LParen) {
                    return Ok(Expr::Var(name));
                }
                let mut args = Vec::new();
                if !self.eat(&Token::RParen) {
                    loop {
                        args.push(self.parse_expr(0)?);
                        if !self.eat(&Token::Comma) {
                            break;
                        }
                    }
                    self.expect(&Token::RParen, "')'")?;
                }
                Ok(Expr::Call { name, args })
            }
            Some(Token::Minus) => Ok(Expr::Neg(Box::new(self.parse_expr(PREFIX_BP)?))),
            Some(Token::LParen) => {
                let inner = self.parse_expr(0)?;
                self.expect(&Token::RParen, "')'")?;
                Ok(inner)
            }
            Some(found) => Err(ParseError::UnexpectedToken {
                found,
                expected: "expression",
            }),
            None => Err(ParseError::UnexpectedEnd {
                expected: "expression",
            }),
        }
    }
}

// ============================================================================
// PROVIDED: runtime errors, the top-level error, builtins
// ============================================================================

/// A failure while evaluating a (syntactically valid) expression.
#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    /// `x / 0` or `x % 0`. We refuse to silently produce `inf` or `NaN`.
    DivisionByZero,
    UnknownVariable(String),
    UnknownFunction(String),
    /// A builtin called with the wrong number of arguments.
    Arity {
        name: String,
        expected: usize,
        found: usize,
    },
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::DivisionByZero => f.write_str("division by zero"),
            EvalError::UnknownVariable(name) => write!(f, "unknown variable '{name}'"),
            EvalError::UnknownFunction(name) => write!(f, "unknown function '{name}'"),
            EvalError::Arity {
                name,
                expected,
                found,
            } => write!(
                f,
                "function '{name}' expects {expected} argument(s), got {found}"
            ),
        }
    }
}

/// Any error the interpreter can report, from any stage.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Lex(LexError),
    Parse(ParseError),
    Eval(EvalError),
}

impl From<LexError> for Error {
    fn from(e: LexError) -> Self {
        Error::Lex(e)
    }
}

impl From<ParseError> for Error {
    fn from(e: ParseError) -> Self {
        Error::Parse(e)
    }
}

impl From<EvalError> for Error {
    fn from(e: EvalError) -> Self {
        Error::Eval(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Lex(e) => write!(f, "lex error: {e}"),
            Error::Parse(e) => write!(f, "parse error: {e}"),
            Error::Eval(e) => write!(f, "runtime error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// Lex and parse one line.
pub fn parse(src: &str) -> Result<Stmt, Error> {
    let tokens = tokenize(src)?;
    Ok(Parser::new(tokens).parse_stmt()?)
}

/// Call a builtin on already-evaluated arguments:
/// `sqrt(x)`, `abs(x)`, `max(a, b)`, `min(a, b)`.
pub fn call_builtin(name: &str, args: &[f64]) -> Result<f64, EvalError> {
    let arity = |expected| EvalError::Arity {
        name: name.to_string(),
        expected,
        found: args.len(),
    };
    match (name, args) {
        ("sqrt", [x]) => Ok(x.sqrt()),
        ("abs", [x]) => Ok(x.abs()),
        ("max", [a, b]) => Ok(a.max(*b)),
        ("min", [a, b]) => Ok(a.min(*b)),
        ("sqrt" | "abs", _) => Err(arity(1)),
        ("max" | "min", _) => Err(arity(2)),
        _ => Err(EvalError::UnknownFunction(name.to_string())),
    }
}

// ============================================================================
// The interpreter
// ============================================================================

/// A tree-walking interpreter that remembers variables between lines.
#[derive(Debug, Clone)]
pub struct Interpreter {
    vars: HashMap<String, f64>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    /// PROVIDED. A fresh interpreter with `pi` and `e` predefined.
    pub fn new() -> Self {
        let vars = HashMap::from([
            ("pi".to_string(), std::f64::consts::PI),
            ("e".to_string(), std::f64::consts::E),
        ]);
        Interpreter { vars }
    }

    /// PROVIDED. Current value of a variable, if bound.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.vars.get(name).copied()
    }

    /// Evaluate an expression against the current variables.
    ///
    /// Takes `&self`: evaluating an expression can never change the
    /// environment, and the signature proves it.
    pub fn eval(&self, expr: &Expr) -> Result<f64, EvalError> {
        let value = match expr {
            Expr::Num(n) => *n,
            Expr::Var(name) => self
                .get(name)
                .ok_or_else(|| EvalError::UnknownVariable(name.clone()))?,
            Expr::Neg(inner) => -self.eval(inner)?,
            Expr::Binary { op, lhs, rhs } => {
                let (a, b) = (self.eval(lhs)?, self.eval(rhs)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div | BinOp::Rem if b == 0.0 => return Err(EvalError::DivisionByZero),
                    BinOp::Div => a / b,
                    BinOp::Rem => a % b,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call { name, args } => {
                // Collecting an iterator of Results into Result<Vec<_>, _>
                // stops at the first error.
                let values = args
                    .iter()
                    .map(|arg| self.eval(arg))
                    .collect::<Result<Vec<_>, _>>()?;
                call_builtin(name, &values)?
            }
        };
        Ok(value)
    }

    /// Lex, parse and run one line. `let` binds the variable (only if the
    /// value evaluated successfully) and returns the value.
    pub fn run(&mut self, src: &str) -> Result<f64, Error> {
        match parse(src)? {
            Stmt::Expr(expr) => Ok(self.eval(&expr)?),
            Stmt::Let { name, value } => {
                let v = self.eval(&value)?;
                self.vars.insert(name, v);
                Ok(v)
            }
        }
    }
}

// ============================================================================
// ★ Pretty-printer
// ============================================================================

/// Write `e`, wrapped in parentheses if `parens` is true.
fn write_operand(f: &mut fmt::Formatter<'_>, e: &Expr, parens: bool) -> fmt::Result {
    if parens {
        write!(f, "({e})")
    } else {
        write!(f, "{e}")
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Var(name) => f.write_str(name),
            Expr::Call { name, args } => {
                write!(f, "{name}(")?;
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{arg}")?;
                }
                f.write_str(")")
            }
            Expr::Neg(inner) => {
                f.write_str("-")?;
                write_operand(f, inner, inner.precedence() < self.precedence())
            }
            Expr::Binary { op, lhs, rhs } => {
                let p = op.precedence();
                // A same-level child needs parens on the side the operator
                // does NOT group towards.
                let lhs_parens =
                    lhs.precedence() < p || (lhs.precedence() == p && op.is_right_assoc());
                // A unary minus on the right never needs parens: `-` can start
                // any operand, and it only absorbs `^`, which binds tighter anyway.
                let rhs_parens = !matches!(**rhs, Expr::Neg(_))
                    && (rhs.precedence() < p || (rhs.precedence() == p && !op.is_right_assoc()));
                write_operand(f, lhs, lhs_parens)?;
                write!(f, " {} ", op.symbol())?;
                write_operand(f, rhs, rhs_parens)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> Result<f64, Error> {
        Interpreter::new().run(src)
    }

    fn ok(src: &str) -> f64 {
        run(src).unwrap_or_else(|e| panic!("{src:?} failed: {e}"))
    }

    fn eval_err(src: &str) -> EvalError {
        match run(src) {
            Err(Error::Eval(e)) => e,
            other => panic!("expected a runtime error for {src:?}, got {other:?}"),
        }
    }

    #[test]
    fn arithmetic_and_precedence() {
        assert_eq!(ok("1 + 2 * 3"), 7.0);
        assert_eq!(ok("(1 + 2) * 3"), 9.0);
        assert_eq!(ok("1 - 2 - 3"), -4.0);
        assert_eq!(ok("10 / 4"), 2.5);
        assert_eq!(ok("7 % 3"), 1.0);
        assert_eq!(ok("2 ^ 3 ^ 2"), 512.0);
        assert_eq!(ok("-2 ^ 2"), -4.0);
        assert_eq!(ok("(-2) ^ 2"), 4.0);
        assert_eq!(ok("2 ^ -1"), 0.5);
        assert_eq!(ok("--3"), 3.0);
    }

    #[test]
    fn builtins_and_constants() {
        assert_eq!(ok("sqrt(16)"), 4.0);
        assert_eq!(ok("abs(-3)"), 3.0);
        assert_eq!(ok("max(3, 7)"), 7.0);
        assert_eq!(ok("min(3, 7)"), 3.0);
        assert_eq!(ok("max(sqrt(16), 2 ^ 3) + 1"), 9.0);
        assert_eq!(ok("pi"), std::f64::consts::PI);
        assert_eq!(ok("e"), std::f64::consts::E);
    }

    #[test]
    fn eval_works_on_a_hand_built_ast() {
        let expr = Expr::Binary {
            op: BinOp::Mul,
            lhs: Box::new(Expr::Neg(Box::new(Expr::Num(4.0)))),
            rhs: Box::new(Expr::Var("pi".to_string())),
        };
        assert_eq!(
            Interpreter::new().eval(&expr),
            Ok(-4.0 * std::f64::consts::PI)
        );
    }

    #[test]
    fn let_binds_and_returns_the_value() {
        let mut interp = Interpreter::new();
        assert_eq!(interp.run("let x = 6"), Ok(6.0));
        assert_eq!(interp.get("x"), Some(6.0));
        assert_eq!(interp.run("x * 7"), Ok(42.0));
        assert_eq!(interp.run("let x = x + 1"), Ok(7.0));
        assert_eq!(
            interp.run("let area = pi * x ^ 2"),
            Ok(std::f64::consts::PI * 49.0)
        );
        assert_eq!(interp.get("x"), Some(7.0));
    }

    #[test]
    fn interpreters_do_not_share_variables() {
        let mut a = Interpreter::new();
        a.run("let shared = 1").unwrap();
        let b = Interpreter::new();
        assert_eq!(b.get("shared"), None);
    }

    #[test]
    fn division_by_zero_is_an_error() {
        assert_eq!(eval_err("1 / 0"), EvalError::DivisionByZero);
        assert_eq!(eval_err("5 % (2 - 2)"), EvalError::DivisionByZero);
        assert_eq!(eval_err("max(1, 1 / 0)"), EvalError::DivisionByZero);
        assert_eq!(
            run("1 / 0").unwrap_err().to_string(),
            "runtime error: division by zero"
        );
    }

    #[test]
    fn unknown_variable_is_an_error() {
        assert_eq!(
            eval_err("y + 1"),
            EvalError::UnknownVariable("y".to_string())
        );
        assert_eq!(
            run("2 * radius").unwrap_err().to_string(),
            "runtime error: unknown variable 'radius'"
        );
    }

    #[test]
    fn bad_function_calls_are_errors() {
        assert_eq!(
            eval_err("foo(1)"),
            EvalError::UnknownFunction("foo".to_string())
        );
        assert_eq!(
            eval_err("max(1)"),
            EvalError::Arity {
                name: "max".to_string(),
                expected: 2,
                found: 1
            }
        );
        assert_eq!(
            run("sqrt(1, 2)").unwrap_err().to_string(),
            "runtime error: function 'sqrt' expects 1 argument(s), got 2"
        );
    }

    #[test]
    fn failed_let_does_not_bind() {
        let mut interp = Interpreter::new();
        assert!(interp.run("let z = 1 / 0").is_err());
        assert_eq!(interp.get("z"), None);
        interp.run("let x = 1").unwrap();
        assert!(interp.run("let x = nope").is_err());
        assert_eq!(interp.get("x"), Some(1.0));
    }

    #[test]
    fn lex_and_parse_errors_propagate() {
        assert_eq!(
            run("1 +"),
            Err(Error::Parse(ParseError::UnexpectedEnd {
                expected: "expression"
            }))
        );
        assert_eq!(
            run("2 # 3"),
            Err(Error::Lex(LexError::UnexpectedChar { ch: '#', pos: 2 }))
        );
        assert_eq!(
            run("(1").unwrap_err().to_string(),
            "parse error: expected ')', found end of input"
        );
    }

    fn pretty(src: &str) -> String {
        match parse(src) {
            Ok(Stmt::Expr(e)) => e.to_string(),
            other => panic!("expected an expression for {src:?}, got {other:?}"),
        }
    }

    #[test]
    fn star_display_basics() {
        assert_eq!(pretty("42"), "42");
        assert_eq!(pretty("2.5*r"), "2.5 * r");
        assert_eq!(pretty("max( 1+2 , -x )"), "max(1 + 2, -x)");
        assert_eq!(pretty("f()"), "f()");
        assert_eq!(pretty("((x))"), "x");
    }

    #[test]
    fn star_display_uses_minimal_parentheses() {
        let cases = [
            ("1 + 2 * 3", "1 + 2 * 3"),
            ("1 + (2 * 3)", "1 + 2 * 3"),
            ("(1 + 2) * 3", "(1 + 2) * 3"),
            ("(1 - 2) - 3", "1 - 2 - 3"),
            ("1 - (2 - 3)", "1 - (2 - 3)"),
            ("1 + (2 + 3)", "1 + (2 + 3)"),
            ("8 / (4 / 2)", "8 / (4 / 2)"),
            ("(8 % 3) * 2", "8 % 3 * 2"),
            ("8 % (3 * 2)", "8 % (3 * 2)"),
            ("2 ^ (3 ^ 2)", "2 ^ 3 ^ 2"),
            ("(2 ^ 3) ^ 2", "(2 ^ 3) ^ 2"),
        ];
        for (src, want) in cases {
            assert_eq!(pretty(src), want, "pretty-printing {src:?}");
        }
    }

    #[test]
    fn star_display_unary_minus() {
        let cases = [
            ("-(2 ^ 2)", "-2 ^ 2"),
            ("(-2) ^ 2", "(-2) ^ 2"),
            ("(-2) * 3", "-2 * 3"),
            ("-(2 * 3)", "-(2 * 3)"),
            ("-(1 + x)", "-(1 + x)"),
            ("2 * (-3)", "2 * -3"),
            ("1 - (-1)", "1 - -1"),
            ("2 ^ (-1)", "2 ^ -1"),
        ];
        for (src, want) in cases {
            assert_eq!(pretty(src), want, "pretty-printing {src:?}");
        }
    }

    #[test]
    fn star_display_round_trips() {
        let sources = [
            "1 + 2 * 3 ^ 4 ^ 5 - 6 / -7 % 8",
            "((1 + 2) * (3 - 4)) ^ (5 % 6)",
            "-(-2) ^ 2",
            "- -x",
            "-(a + b) * -(c - d) / e",
            "max(min(a, (b)), -(c ^ 2)) ^ (1 / 2)",
            "(((2 ^ 3) ^ 4) ^ 5)",
        ];
        for src in sources {
            let Ok(Stmt::Expr(ast)) = parse(src) else {
                panic!("{src:?} should parse");
            };
            let printed = ast.to_string();
            assert_eq!(
                parse(&printed),
                Ok(Stmt::Expr(ast)),
                "{src:?} printed as {printed:?}, which parses differently"
            );
        }
    }
}
