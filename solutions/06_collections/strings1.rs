//! # strings1 — UTF-8 without tears
//!
//! Reference solution.

pub fn reverse_chars(s: &str) -> String {
    s.chars().rev().collect()
}

pub fn capitalize_words(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}

pub fn char_and_byte_len(s: &str) -> (usize, usize) {
    (s.chars().count(), s.len())
}

pub fn is_palindrome(s: &str) -> bool {
    let cleaned: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    cleaned.iter().eq(cleaned.iter().rev())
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
