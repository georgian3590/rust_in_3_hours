//! # capstone2 — The parser: precedence climbing
//!
//! Reference solution.

use std::fmt;

// ============================================================================
// PROVIDED: you don't need to edit this (the lexer from capstone1)
// ============================================================================

/// A lexical token.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// A number literal such as `3` or `2.5`.
    Num(f64),
    /// An identifier such as `x`, `rate_2` or `sqrt`.
    Ident(String),
    /// The keyword `let`.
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

impl std::error::Error for LexError {}

/// Turn source text into tokens (complete implementation from capstone1).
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
// PROVIDED: the AST and error types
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

/// An expression tree. `Box` gives the recursive variants a known size.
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

/// A complete input line.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// `let name = value`
    Let { name: String, value: Expr },
    /// A bare expression.
    Expr(Expr),
}

/// A parsing failure. `expected` describes what the parser wanted:
/// one of `"expression"`, `"')'"`, `"'='"`, `"variable name"`, `"end of input"`.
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

impl std::error::Error for ParseError {}

/// Any error from source text to AST.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Lex(LexError),
    Parse(ParseError),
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

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Lex(e) => write!(f, "lex error: {e}"),
            Error::Parse(e) => write!(f, "parse error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// Lex and parse one line. Both `?` conversions go through the `From` impls above.
pub fn parse(src: &str) -> Result<Stmt, Error> {
    let tokens = tokenize(src)?;
    Ok(Parser::new(tokens).parse_stmt()?)
}

// ============================================================================
// The parser
// ============================================================================

/// Binding power of prefix `-`: higher than `*` (so `-2 * 3` is `(-2) * 3`)
/// but lower than the left side of `^` (so `-2 ^ 2` is `-(2 ^ 2)`).
const PREFIX_BP: u8 = 5;

/// `(operator, left binding power, right binding power)` for infix tokens.
///
/// Left-associative operators have `left < right`: the right operand refuses
/// to absorb another operator of the same level. `^` is the opposite.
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

/// A recursive-descent parser over an owned token stream.
pub struct Parser {
    tokens: std::iter::Peekable<std::vec::IntoIter<Token>>,
}

impl Parser {
    /// PROVIDED.
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens: tokens.into_iter().peekable(),
        }
    }

    /// PROVIDED. Look at the next token without consuming it.
    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    /// PROVIDED. Consume the next token.
    fn advance(&mut self) -> Option<Token> {
        self.tokens.next()
    }

    /// PROVIDED. Consume the next token if it equals `tok`; report whether it did.
    fn eat(&mut self, tok: &Token) -> bool {
        self.tokens.next_if_eq(tok).is_some()
    }

    /// PROVIDED. Consume `want` or fail with a `ParseError` mentioning `expected`.
    fn expect(&mut self, want: &Token, expected: &'static str) -> Result<(), ParseError> {
        match self.advance() {
            Some(tok) if tok == *want => Ok(()),
            Some(found) => Err(ParseError::UnexpectedToken { found, expected }),
            None => Err(ParseError::UnexpectedEnd { expected }),
        }
    }

    /// Parse a whole line: `let NAME = expr` or `expr`, then require end of input.
    pub fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        let stmt = if self.eat(&Token::Let) {
            let name = match self.advance() {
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

        match self.advance() {
            None => Ok(stmt),
            Some(found) => Err(ParseError::UnexpectedToken {
                found,
                expected: "end of input",
            }),
        }
    }

    /// Precedence climbing: parse an operand, then keep folding in operators
    /// whose left binding power is at least `min_bp`.
    fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_prefix()?;

        // `infix_binding_power` returns an owned tuple, so the borrow from
        // `peek` ends before we call `advance`.
        while let Some((op, l_bp, r_bp)) = self.peek().and_then(infix_binding_power) {
            if l_bp < min_bp {
                break;
            }
            self.advance();
            let rhs = self.parse_expr(r_bp)?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    /// An operand: number, variable, call, parenthesised expression, or `-operand`.
    fn parse_prefix(&mut self) -> Result<Expr, ParseError> {
        match self.advance() {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Render an AST as an S-expression: `1 + 2 * 3` → `(+ 1 (* 2 3))`.
    fn sexpr(e: &Expr) -> String {
        match e {
            Expr::Num(n) => n.to_string(),
            Expr::Var(name) => name.clone(),
            Expr::Neg(inner) => format!("(neg {})", sexpr(inner)),
            Expr::Binary { op, lhs, rhs } => {
                let sym = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Rem => "%",
                    BinOp::Pow => "^",
                };
                format!("({sym} {} {})", sexpr(lhs), sexpr(rhs))
            }
            Expr::Call { name, args } => {
                let mut s = format!("({name}");
                for arg in args {
                    s.push(' ');
                    s.push_str(&sexpr(arg));
                }
                s.push(')');
                s
            }
        }
    }

    fn sx(src: &str) -> String {
        match parse(src) {
            Ok(Stmt::Expr(e)) => sexpr(&e),
            other => panic!("expected an expression statement for {src:?}, got {other:?}"),
        }
    }

    fn parse_err(src: &str) -> ParseError {
        match parse(src) {
            Err(Error::Parse(e)) => e,
            other => panic!("expected a parse error for {src:?}, got {other:?}"),
        }
    }

    fn unexpected(found: Token, expected: &'static str) -> ParseError {
        ParseError::UnexpectedToken { found, expected }
    }

    fn end(expected: &'static str) -> ParseError {
        ParseError::UnexpectedEnd { expected }
    }

    #[test]
    fn atoms() {
        assert_eq!(sx("42"), "42");
        assert_eq!(sx("2.5"), "2.5");
        assert_eq!(sx("x"), "x");
    }

    #[test]
    fn ast_shape_is_exact() {
        let expected = Stmt::Expr(Expr::Binary {
            op: BinOp::Add,
            lhs: Box::new(Expr::Num(1.0)),
            rhs: Box::new(Expr::Var("x".to_string())),
        });
        assert_eq!(parse("1 + x"), Ok(expected));
        assert_eq!(
            parse("-y"),
            Ok(Stmt::Expr(Expr::Neg(Box::new(Expr::Var("y".to_string())))))
        );
    }

    #[test]
    fn multiplicative_binds_tighter_than_additive() {
        assert_eq!(sx("1 + 2 * 3"), "(+ 1 (* 2 3))");
        assert_eq!(sx("1 * 2 + 3"), "(+ (* 1 2) 3)");
        assert_eq!(sx("1 + 2 % 3 - 4 / 5"), "(- (+ 1 (% 2 3)) (/ 4 5))");
    }

    #[test]
    fn same_level_operators_are_left_associative() {
        assert_eq!(sx("1 - 2 - 3"), "(- (- 1 2) 3)");
        assert_eq!(sx("8 / 4 / 2"), "(/ (/ 8 4) 2)");
        assert_eq!(sx("1 + 2 - 3 + 4"), "(+ (- (+ 1 2) 3) 4)");
        assert_eq!(sx("8 % 3 * 2"), "(* (% 8 3) 2)");
    }

    #[test]
    fn power_is_right_associative_and_binds_tightest() {
        assert_eq!(sx("2 ^ 3 ^ 2"), "(^ 2 (^ 3 2))");
        assert_eq!(sx("2 * 3 ^ 2"), "(* 2 (^ 3 2))");
        assert_eq!(sx("2 ^ 3 * 4"), "(* (^ 2 3) 4)");
    }

    #[test]
    fn parentheses_override_precedence() {
        assert_eq!(sx("(1 + 2) * 3"), "(* (+ 1 2) 3)");
        assert_eq!(sx("((x))"), "x");
        assert_eq!(sx("(2 ^ 3) ^ 2"), "(^ (^ 2 3) 2)");
        assert_eq!(sx("1 - (2 - 3)"), "(- 1 (- 2 3))");
    }

    #[test]
    fn unary_minus() {
        assert_eq!(sx("-x"), "(neg x)");
        assert_eq!(sx("-2 * 3"), "(* (neg 2) 3)");
        assert_eq!(sx("-(1 + 2)"), "(neg (+ 1 2))");
        assert_eq!(sx("1 - -1"), "(- 1 (neg 1))");
        assert_eq!(sx("--x"), "(neg (neg x))");
    }

    #[test]
    fn unary_minus_binds_looser_than_power() {
        // Maths convention (and Python's): -2^2 == -(2^2) == -4.
        assert_eq!(sx("-2 ^ 2"), "(neg (^ 2 2))");
        assert_eq!(sx("2 ^ -1"), "(^ 2 (neg 1))");
        assert_eq!(sx("(-2) ^ 2"), "(^ (neg 2) 2)");
    }

    #[test]
    fn function_calls() {
        assert_eq!(sx("sqrt(x)"), "(sqrt x)");
        assert_eq!(sx("f()"), "(f)");
        assert_eq!(sx("max(1, 2 + 3)"), "(max 1 (+ 2 3))");
        assert_eq!(
            sx("max(min(a, b), -c) * 2"),
            "(* (max (min a b) (neg c)) 2)"
        );
    }

    #[test]
    fn everything_at_once() {
        assert_eq!(
            sx("1 + 2 * 3 ^ 4 ^ 5 - 6 / -7 % 8"),
            "(- (+ 1 (* 2 (^ 3 (^ 4 5)))) (% (/ 6 (neg 7)) 8))"
        );
    }

    #[test]
    fn let_statements() {
        let expected = Stmt::Let {
            name: "x".to_string(),
            value: Expr::Binary {
                op: BinOp::Add,
                lhs: Box::new(Expr::Num(1.0)),
                rhs: Box::new(Expr::Num(2.0)),
            },
        };
        assert_eq!(parse("let x = 1 + 2"), Ok(expected));
        assert!(matches!(
            parse("let r2 = r ^ 2"),
            Ok(Stmt::Let { ref name, .. }) if name == "r2"
        ));
    }

    #[test]
    fn error_missing_operand() {
        assert_eq!(parse_err(""), end("expression"));
        assert_eq!(parse_err("1 +"), end("expression"));
        assert_eq!(parse_err("-"), end("expression"));
        assert_eq!(parse_err("1 + * 2"), unexpected(Token::Star, "expression"));
        assert_eq!(parse_err(")"), unexpected(Token::RParen, "expression"));
    }

    #[test]
    fn error_trailing_tokens() {
        assert_eq!(
            parse_err("1 2"),
            unexpected(Token::Num(2.0), "end of input")
        );
        assert_eq!(
            parse_err("(1 + 2))"),
            unexpected(Token::RParen, "end of input")
        );
        assert_eq!(
            parse_err("x y"),
            unexpected(Token::Ident("y".into()), "end of input")
        );
    }

    #[test]
    fn error_unclosed_or_bad_calls() {
        assert_eq!(parse_err("(1 + 2"), end("')'"));
        assert_eq!(parse_err("max(1, 2"), end("')'"));
        assert_eq!(parse_err("max(1 2)"), unexpected(Token::Num(2.0), "')'"));
        assert_eq!(parse_err("f(,)"), unexpected(Token::Comma, "expression"));
        assert_eq!(parse_err("f(1,)"), unexpected(Token::RParen, "expression"));
    }

    #[test]
    fn error_malformed_let() {
        assert_eq!(parse_err("let"), end("variable name"));
        assert_eq!(parse_err("let = 3"), unexpected(Token::Eq, "variable name"));
        assert_eq!(parse_err("let x 3"), unexpected(Token::Num(3.0), "'='"));
        assert_eq!(parse_err("let x ="), end("expression"));
        assert_eq!(parse_err("1 + let"), unexpected(Token::Let, "expression"));
    }

    #[test]
    fn error_messages_are_readable() {
        let msg = |src: &str| parse(src).unwrap_err().to_string();
        assert_eq!(
            msg("1 + * 2"),
            "parse error: expected expression, found '*'"
        );
        assert_eq!(msg("(1"), "parse error: expected ')', found end of input");
        assert_eq!(
            msg("1 2"),
            "parse error: expected end of input, found number 2"
        );
        // Lex errors pass straight through `parse` thanks to `?` + `From`.
        assert_eq!(
            parse("1 $"),
            Err(Error::Lex(LexError::UnexpectedChar { ch: '$', pos: 2 }))
        );
    }
}
