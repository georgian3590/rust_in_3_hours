<!-- minutes: 30 -->
# Capstone: build an interpreter

Time to put every piece of the course together. You'll build a complete, working expression interpreter in three stages: a **lexer**, a **precedence-climbing parser**, and a **tree-walking evaluator + minimal-parens pretty-printer**.

## What the language supports

* Floating-point numbers: `42`, `3.25`, `0.5`
* Binary operators with proper precedence and associativity:
  * `+`, `-` (lowest, left-associative)
  * `*`, `/`, `%` (middle, left-associative)
  * Unary `-` (tighter than `*`, looser than `^`, so `-2 ^ 2 == -(2 ^ 2) == -4`)
  * `^` (highest, **right-associative**, so `2 ^ 3 ^ 2 == 2 ^ (3 ^ 2) == 512`)
* Parentheses: `(1 + 2) * 3`
* Variables and predefined constants (`pi`, `e`), plus `let name = expr`
* Builtin functions: `sqrt(x)`, `abs(x)`, `max(a, b)`, `min(a, b)`
* Rich structured errors with byte positions and `Display` impls

## Architecture

```text
  source (&str)
      │
      ▼  capstone1: tokenize()      ──▶ LexError { UnexpectedChar, BadNumber }
  Vec<Token>
      │
      ▼  capstone2: Parser          ──▶ ParseError { UnexpectedToken, UnexpectedEnd }
  Stmt (Let | Expr) with Box<Expr> AST
      │
      ▼  capstone3: Interpreter     ──▶ EvalError { DivisionByZero, UnknownVariable, ... }
  f64  (+ Display pretty-printer)
```

Each stage maps cleanly to Rust strengths:

| Concept from the course | Where it shows up here |
|---|---|
| `enum` + exhaustive `match` | `Token`, `BinOp`, `Expr`, `Stmt`, and all error enums |
| `Box<T>` | Recursive `Expr` variants (`Neg`, `Binary`) |
| `Result` + `From` + `?` | Unified `Error` wrapping `LexError`, `ParseError`, `EvalError` |
| Iterators & `Peekable` | `char_indices().peekable()` in lexer, `IntoIter<Token>` in parser |
| `HashMap<String, f64>` | Variable environment in `Interpreter` |
| `Display` & `std::error::Error` | Readable errors and the ★ minimal-parenthesis AST printer |

## How precedence climbing works

Instead of writing separate functions for every precedence level, assign each infix operator a `(left_bp, right_bp)` pair of binding powers:

| Operator | Left BP | Right BP | Associativity |
|---|---|---|---|
| `+`, `-` | `1` | `2` | Left (`l < r`) |
| `*`, `/`, `%` | `3` | `4` | Left (`l < r`) |
| Unary `-` | — | `5` | Prefix |
| `^` | `6` | `5` | Right (`l > r`) |

The entire precedence-climbing loop is ten lines of code:

```rust
fn parse_expr_sketch(min_bp: u8) -> u8 {
    // 1. Parse a prefix operand (`lhs`): number, var, call, `(expr)`, or `-expr`.
    // 2. While the next token is an infix op with (l_bp, r_bp):
    //      if l_bp < min_bp { break; }
    //      consume the op;
    //      parse rhs with parse_expr(r_bp);
    //      lhs = Binary { op, lhs, rhs };
    min_bp
}
```

Why does `l < r` make `+` left-associative? In `1 - 2 - 3`, after parsing the first `-` we call `parse_expr(2)`. When it sees the second `-`, its `l_bp` is `1 < 2`, so it **breaks** and returns `2`, leaving `(1 - 2)` to absorb `- 3`. For `2 ^ 3 ^ 2`, `r_bp` is `5 < 6`, so the second `^` **keeps climbing**, producing `2 ^ (3 ^ 2)`.

> [!COMPARE]
> Writing a parser in C means manual heap management and careful cleanup on every error path. In Rust, `Box<Expr>` drops the entire partial AST automatically whenever `?` returns an `Err`. No leaks, no `goto cleanup`.

> [!WARNING]
> **Watch byte offsets in the lexer.** `LexError::pos` is a UTF-8 **byte** offset (exactly what `str::char_indices()` yields), NOT a char index. For multi-byte whitespace like `'\u{3000}'`, slicing `&src[pos..end]` only works with byte offsets.

> [!EXPERT]
> * **Zero-copy tokens.** Here `Token::Ident(String)` owns its text so every exercise stays simple. In a production parser you would write `Token<'src>` holding `&'src str` slices straight out of the source buffer, cutting allocations to near zero.
> * **Stack depth.** Recursive-descent parsers use the call stack for nesting. On adversarial input like `((((...))))`, add a nesting counter limit (or move to an explicit stack) to prevent stack overflow.
> * **Collecting `Result`s.** In `capstone3`, evaluating call arguments uses `args.iter().map(|a| self.eval(a)).collect::<Result<Vec<_>, _>>()?`, which short-circuits on the first error with zero manual loop boilerplate.

```quiz
? Why does `^` have `(left_bp, right_bp) = (6, 5)` while `+` has `(1, 2)`?
- Because `^` only takes integer exponents
+ Because `left_bp > right_bp` makes the recursive call absorb another `^` on the right (right-associative)
- Because `^` must always be lower precedence than unary `-`
- To make `1 + 2 ^ 3` parse as `(1 + 2) ^ 3`
> When `r_bp <= l_bp`, a nested operator of the same precedence satisfies `l_bp >= min_bp` and is parsed into the right subtree first, producing `2 ^ (3 ^ 2)`.

? In `Interpreter::eval(&self, expr: &Expr)`, why does the method take `&self` instead of `&mut self`?
- Because Rust forbids `HashMap` mutation inside `match`
+ Because evaluating an expression cannot mutate variables, and `&self` lets the compiler enforce that invariant
- So it can be called inside a `const fn`
> Only `Interpreter::run` handles `Stmt::Let` and needs `&mut self`. Making `eval` take `&self` documents and proves purity with respect to the environment.
```

## Your turn

Each capstone exercise compiles standalone, so the code from earlier stages is marked **PROVIDED** at the top of the file. Focus on the section below it:

1. **`capstone1`** — implement `tokenize(src: &str) -> Result<Vec<Token>, LexError>`.
2. **`capstone2`** — implement `infix_binding_power`, `Parser::parse_stmt`, `Parser::parse_expr`, and `Parser::parse_prefix`.
3. **`capstone3`** — implement `Interpreter::eval`, `Interpreter::run`, and the ★ minimal-parentheses `Display` impl for `Expr`.
