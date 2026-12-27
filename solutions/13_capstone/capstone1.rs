//! # capstone1 — The lexer: text to tokens
//!
//! Reference solution.

use std::fmt;

// ============================================================================
// PROVIDED: you don't need to edit this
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

/// A lexing failure. `pos` is a BYTE offset into the source (what
/// `str::char_indices` yields), so `&src[pos..]` starts at the culprit.
#[derive(Debug, Clone, PartialEq)]
pub enum LexError {
    /// A character that cannot start any token, such as `$` or `é`.
    UnexpectedChar { ch: char, pos: usize },
    /// A digit/dot run that is not a valid `f64`, such as `1.2.3`.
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

// ============================================================================
// The lexer
// ============================================================================

/// Turn source text into tokens.
///
/// ```text
/// tokenize("let r2 = max(r, 1.5) ^ 2")
///   == Ok([Let, Ident("r2"), Eq, Ident("max"), LParen, Ident("r"), Comma,
///          Num(1.5), RParen, Caret, Num(2.0)])
/// tokenize("1 + $") == Err(UnexpectedChar { ch: '$', pos: 4 })
/// ```
pub fn tokenize(src: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let mut chars = src.char_indices().peekable();

    while let Some((pos, ch)) = chars.next() {
        let token = match ch {
            c if c.is_whitespace() => continue,
            '0'..='9' => {
                // Maximal munch: swallow every digit and dot, then let `parse` judge.
                // Digits and '.' are ASCII, so each is exactly 1 byte wide.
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
                // Keywords are just identifiers with a reserved spelling.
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

#[cfg(test)]
mod tests {
    use super::*;
    use Token::*;

    fn ident(name: &str) -> Token {
        Ident(name.to_string())
    }

    fn lex(src: &str) -> Vec<Token> {
        tokenize(src).unwrap_or_else(|e| panic!("tokenize({src:?}) failed: {e}"))
    }

    #[test]
    fn empty_and_blank_input_give_no_tokens() {
        assert_eq!(lex(""), vec![]);
        assert_eq!(lex("  \t\n  "), vec![]);
    }

    #[test]
    fn single_character_tokens() {
        assert_eq!(
            lex("+-*/%^(),="),
            vec![
                Plus, Minus, Star, Slash, Percent, Caret, LParen, RParen, Comma, Eq
            ]
        );
    }

    #[test]
    fn integers_and_decimals() {
        assert_eq!(
            lex("42 3.25 0.5 007"),
            vec![Num(42.0), Num(3.25), Num(0.5), Num(7.0)]
        );
    }

    #[test]
    fn no_spaces_needed() {
        assert_eq!(
            lex("2*(x+10)"),
            vec![Num(2.0), Star, LParen, ident("x"), Plus, Num(10.0), RParen]
        );
        assert_eq!(lex("2x"), vec![Num(2.0), ident("x")]);
    }

    #[test]
    fn identifiers_and_the_let_keyword() {
        assert_eq!(
            lex("let letter _tmp x2 rate_of_change LET"),
            vec![
                Let,
                ident("letter"),
                ident("_tmp"),
                ident("x2"),
                ident("rate_of_change"),
                ident("LET"),
            ]
        );
    }

    #[test]
    fn full_statement_with_call() {
        assert_eq!(
            lex("let r2 = max(r, 1.5) ^ 2"),
            vec![
                Let,
                ident("r2"),
                Eq,
                ident("max"),
                LParen,
                ident("r"),
                Comma,
                Num(1.5),
                RParen,
                Caret,
                Num(2.0),
            ]
        );
    }

    #[test]
    fn unexpected_character_reports_position() {
        assert_eq!(
            tokenize("1 + $"),
            Err(LexError::UnexpectedChar { ch: '$', pos: 4 })
        );
        assert_eq!(
            tokenize("#"),
            Err(LexError::UnexpectedChar { ch: '#', pos: 0 })
        );
        assert_eq!(
            tokenize("x + é"),
            Err(LexError::UnexpectedChar { ch: 'é', pos: 4 })
        );
    }

    #[test]
    fn position_is_a_byte_offset() {
        // U+3000 IDEOGRAPHIC SPACE is whitespace and 3 bytes long in UTF-8.
        assert_eq!(
            tokenize("x\u{3000}$"),
            Err(LexError::UnexpectedChar { ch: '$', pos: 4 })
        );
    }

    #[test]
    fn malformed_numbers() {
        assert_eq!(
            tokenize("1.2.3"),
            Err(LexError::BadNumber {
                text: "1.2.3".to_string(),
                pos: 0
            })
        );
        assert_eq!(
            tokenize("x = 4..5 + 1"),
            Err(LexError::BadNumber {
                text: "4..5".to_string(),
                pos: 4
            })
        );
    }

    #[test]
    fn first_error_wins() {
        assert_eq!(
            tokenize("$ 1.2.3"),
            Err(LexError::UnexpectedChar { ch: '$', pos: 0 })
        );
    }

    #[test]
    fn error_messages() {
        assert_eq!(
            tokenize("1 + $").unwrap_err().to_string(),
            "unexpected character '$' at position 4"
        );
        assert_eq!(
            tokenize("1.2.3").unwrap_err().to_string(),
            "invalid number '1.2.3' at position 0"
        );
    }
}
