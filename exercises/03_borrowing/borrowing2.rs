//! # borrowing2 — Returning sub-slices without allocating
//!
//! Write zero-allocation functions that accept slices (`&str`, `&[T]`) and
//! return borrowed sub-slices into the input. Notice that the tests verify
//! pointer identity for some functions to ensure you didn't allocate!
//!
//! Useful: `str::trim_start`, `str::find`, `char_indices`, `slice::split_at`,
//! `slice::iter`, `as_bytes`.

/// Return the first whitespace-separated word of `s` (skipping leading spaces),
/// or `""` if `s` has no non-whitespace characters.
///
/// ```text
/// first_word("  hello world") == "hello"
/// first_word("solo")          == "solo"
/// first_word("   ")           == ""
/// ```
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// Split `s` at the first occurrence of `sep`, returning `(before, after)`
/// without `sep`. If `sep` is not present, return `None`.
///
/// ```text
/// split_once_ascii("k=v=2", '=') == Some(("k", "v=2"))
/// split_once_ascii("none", '=')  == None
/// ```
pub fn split_once_char(s: &str, sep: char) -> Option<(&str, &str)> {
    todo!()
}

/// Longest common prefix shared by every string in `words`.
/// Must be safe for UTF-8 (do not split a multi-byte char!) and return a
/// sub-slice of `words[0]` (or `""` if `words` is empty).
///
/// ```text
/// longest_common_prefix(&["flower", "flow", "flight"]) == "fl"
/// longest_common_prefix(&["café", "cafetería"])        == "caf"
/// longest_common_prefix(&[])                           == ""
/// ```
pub fn longest_common_prefix<'a>(words: &[&'a str]) -> &'a str {
    todo!()
}

/// Remove leading and trailing elements equal to `target` from a slice.
///
/// ```text
/// trim_slice(&[0, 0, 1, 0, 2, 0], &0) == &[1, 0, 2]
/// trim_slice(&[0, 0], &0)             == &[]
/// ```
pub fn trim_slice<'a, T: PartialEq>(slice: &'a [T], target: &T) -> &'a [T] {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_basic_and_unicode() {
        assert_eq!(first_word("  hello world"), "hello");
        assert_eq!(first_word("solo"), "solo");
        assert_eq!(first_word("   \t\n "), "");
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("café au lait"), "café");
    }

    #[test]
    fn first_word_is_subslice() {
        let s = String::from("  rustaceans unite");
        let w = first_word(&s);
        assert_eq!(w, "rustaceans");
        let start = s.as_ptr() as usize;
        let end = start + s.len();
        assert!((start..end).contains(&(w.as_ptr() as usize)));
    }

    #[test]
    fn split_once_works() {
        assert_eq!(split_once_char("k=v=2", '='), Some(("k", "v=2")));
        assert_eq!(split_once_char("é=ok", '='), Some(("é", "ok")));
        assert_eq!(split_once_char("none", '='), None);
        assert_eq!(split_once_char("=rest", '='), Some(("", "rest")));
    }

    #[test]
    fn common_prefix_ascii_and_utf8() {
        assert_eq!(longest_common_prefix(&["flower", "flow", "flight"]), "fl");
        assert_eq!(longest_common_prefix(&["dog", "racecar", "car"]), "");
        assert_eq!(longest_common_prefix(&["alone"]), "alone");
        assert_eq!(longest_common_prefix(&[]), "");
        assert_eq!(longest_common_prefix(&["café", "cafetería"]), "caf");
        assert_eq!(longest_common_prefix(&["🦀a", "🦀b"]), "🦀");
    }

    #[test]
    fn common_prefix_borrows_first_word() {
        let first = String::from("prefix_one");
        let second = String::from("prefix_two");
        let p = longest_common_prefix(&[&first, &second]);
        assert_eq!(p, "prefix_");
        assert_eq!(p.as_ptr(), first.as_ptr());
    }

    #[test]
    fn trim_slice_works() {
        assert_eq!(trim_slice(&[0, 0, 1, 0, 2, 0], &0), &[1, 0, 2]);
        assert_eq!(trim_slice(&[0, 0], &0), &[]);
        assert_eq!(trim_slice::<i32>(&[], &0), &[]);
        assert_eq!(trim_slice(&[1, 2, 3], &0), &[1, 2, 3]);
    }
}
