//! # strings1 — UTF-8 without tears
//!
//! Implement the functions below so they are correct for ANY valid UTF-8,
//! not just ASCII. The tests use accented letters, CJK and emoji, so byte
//! indexing shortcuts will fail (or panic).
//!
//! Remember the three levels: bytes (`len`, `as_bytes`), chars (`chars`,
//! `char_indices`), and grapheme clusters (not in std; out of scope here).
//!
//! Useful: `chars().rev()`, `split_whitespace`, `char::to_uppercase` (returns an
//! iterator!), `char_indices().nth(..)`, `chars().count()`, `char::is_alphanumeric`,
//! `char::to_lowercase`, `collect::<String>()`, `[..].join(" ")`.

/// Reverse a string by `char` (Unicode scalar value).
///
/// ```text
/// reverse_chars("héllo") == "olléh"
/// reverse_chars("日本語") == "語本日"
/// ```
pub fn reverse_chars(s: &str) -> String {
    todo!()
}

/// Uppercase the first char of every whitespace-separated word and leave the
/// rest of each word unchanged. Words in the output are separated by a single
/// space; leading/trailing whitespace disappears.
///
/// Careful: some chars uppercase to MORE than one char (`'ß'` → `"SS"`).
///
/// ```text
/// capitalize_words("hello wörld")   == "Hello Wörld"
/// capitalize_words("  élan   vital ") == "Élan Vital"
/// ```
pub fn capitalize_words(s: &str) -> String {
    todo!()
}

/// The longest prefix of `s` containing at most `max_chars` chars.
/// Must never panic, and must return a slice of `s` (no allocation).
///
/// ```text
/// truncate_chars("héllo", 2) == "hé"
/// truncate_chars("🦀🦀🦀", 1) == "🦀"
/// truncate_chars("abc", 10) == "abc"
/// ```
pub fn truncate_chars(s: &str, max_chars: usize) -> &str {
    todo!()
}

/// `(number of chars, number of bytes)`.
///
/// ```text
/// char_and_byte_len("héllo") == (5, 6)
/// char_and_byte_len("🦀")    == (1, 4)
/// ```
pub fn char_and_byte_len(s: &str) -> (usize, usize) {
    todo!()
}

/// Is `s` a palindrome when you ignore case and every non-alphanumeric char?
/// Case folding must be Unicode-aware (`'É'` and `'é'` are equal).
///
/// ```text
/// is_palindrome("A man, a plan, a canal: Panama") == true
/// is_palindrome("Été") == true
/// ```
pub fn is_palindrome(s: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_ascii_and_unicode() {
        assert_eq!(reverse_chars("abc"), "cba");
        assert_eq!(reverse_chars("héllo"), "olléh");
        assert_eq!(reverse_chars("日本語"), "語本日");
        assert_eq!(reverse_chars("a🦀b"), "b🦀a");
        assert_eq!(reverse_chars(""), "");
    }

    #[test]
    fn reverse_is_by_scalar_value_not_grapheme() {
        // "é" written as 'e' + COMBINING ACUTE ACCENT (U+0301) is ONE grapheme
        // but TWO chars. Reversing by char detaches the accent. Fixing this
        // needs grapheme segmentation (the `unicode-segmentation` crate).
        assert_eq!(reverse_chars("e\u{301}x"), "x\u{301}e");
    }

    #[test]
    fn capitalize_basic() {
        assert_eq!(capitalize_words("hello world"), "Hello World");
        assert_eq!(capitalize_words("hello wörld"), "Hello Wörld");
        assert_eq!(capitalize_words("rust IS fun"), "Rust IS Fun");
    }

    #[test]
    fn capitalize_non_ascii_first_letters() {
        assert_eq!(capitalize_words("élan vital"), "Élan Vital");
        assert_eq!(capitalize_words("ñandú über"), "Ñandú Über");
        assert_eq!(capitalize_words("日本 語"), "日本 語");
    }

    #[test]
    fn capitalize_normalizes_whitespace() {
        assert_eq!(capitalize_words("  élan   vital "), "Élan Vital");
        assert_eq!(capitalize_words("a\tb\nc"), "A B C");
        assert_eq!(capitalize_words("   "), "");
        assert_eq!(capitalize_words(""), "");
    }

    #[test]
    fn capitalize_handles_multi_char_uppercase() {
        assert_eq!(capitalize_words("ßtraße"), "SStraße");
    }

    #[test]
    fn truncate_at_char_boundaries() {
        assert_eq!(truncate_chars("héllo", 2), "hé");
        assert_eq!(truncate_chars("héllo", 1), "h");
        assert_eq!(truncate_chars("🦀🦀🦀", 1), "🦀");
        assert_eq!(truncate_chars("日本語", 2), "日本");
    }

    #[test]
    fn truncate_edge_cases() {
        assert_eq!(truncate_chars("abc", 10), "abc");
        assert_eq!(truncate_chars("abc", 3), "abc");
        assert_eq!(truncate_chars("abc", 0), "");
        assert_eq!(truncate_chars("", 5), "");
    }

    #[test]
    fn truncate_returns_a_subslice() {
        let s = String::from("héllo wörld");
        let t = truncate_chars(&s, 4);
        assert_eq!(t, "héll");
        assert_eq!(t.as_ptr(), s.as_ptr(), "should borrow from the input, not allocate");
    }

    #[test]
    fn counts_chars_and_bytes() {
        assert_eq!(char_and_byte_len("hello"), (5, 5));
        assert_eq!(char_and_byte_len("héllo"), (5, 6));
        assert_eq!(char_and_byte_len("🦀"), (1, 4));
        assert_eq!(char_and_byte_len("日本語"), (3, 9));
        assert_eq!(char_and_byte_len("e\u{301}"), (2, 3));
        assert_eq!(char_and_byte_len(""), (0, 0));
    }

    #[test]
    fn palindromes() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("Été"));
        assert!(is_palindrome("été"));
        assert!(is_palindrome("No 'x' in Nixon"));
        assert!(is_palindrome(""));
        assert!(is_palindrome("!!"));
    }

    #[test]
    fn not_palindromes() {
        assert!(!is_palindrome("rust"));
        assert!(!is_palindrome("ab"));
        assert!(!is_palindrome("étè"));
    }
}
