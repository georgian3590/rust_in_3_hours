//! # borrowing2 — Returning sub-slices without allocating
//!
//! Reference solution.

pub fn first_word(s: &str) -> &str {
    let s = s.trim_start();
    match s.find(char::is_whitespace) {
        Some(idx) => &s[..idx],
        None => s,
    }
}

pub fn split_once_char(s: &str, sep: char) -> Option<(&str, &str)> {
    let idx = s.find(sep)?;
    Some((&s[..idx], &s[idx + sep.len_utf8()..]))
}

pub fn longest_common_prefix<'a>(words: &[&'a str]) -> &'a str {
    let Some(&first) = words.first() else {
        return "";
    };
    let mut end = first.len();
    for &word in &words[1..] {
        let mut matched = 0;
        for ((i, c1), c2) in first.char_indices().zip(word.chars()) {
            if c1 != c2 {
                break;
            }
            matched = i + c1.len_utf8();
        }
        end = end.min(matched);
    }
    &first[..end]
}

pub fn trim_slice<'a, T: PartialEq>(slice: &'a [T], target: &T) -> &'a [T] {
    let start = slice.iter().position(|x| x != target).unwrap_or(slice.len());
    let slice = &slice[start..];
    let end = slice.iter().rposition(|x| x != target).map_or(0, |i| i + 1);
    &slice[..end]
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
