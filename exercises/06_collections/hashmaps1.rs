//! # hashmaps1 — The entry API and deterministic grouping
//!
//! `HashMap` iteration order is randomized per process (HashDoS protection),
//! so these functions return sorted `Vec`s or `BTreeMap`-backed orderings for
//! deterministic testing.
//!
//! Use the `entry` API (`or_insert`, `or_default`, `and_modify`) rather than
//! double-lookup `if map.contains_key(...) { ... } else { map.insert(...) }`.

use std::collections::HashMap;

/// Count case-insensitive word frequencies. Words are split on whitespace and
/// stripped of leading/trailing non-alphanumeric chars; empty words are ignored.
/// Return `(word, count)` sorted by descending count, then ascending word.
pub fn word_frequencies(text: &str) -> Vec<(String, usize)> {
    todo!()
}

/// Group words that are anagrams of each other (case-insensitive).
/// Sort words inside each group ascending, and sort the groups by their first word.
///
/// ```text
/// group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"])
///   == [["ate", "eat", "tea"], ["bat"], ["nat", "tan"]]
/// ```
pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    todo!()
}

/// Invert a map of `item -> category` into `category -> sorted Vec<item>`.
/// Return `(category, items)` sorted by category.
pub fn invert_map(input: &HashMap<&str, &str>) -> Vec<(String, Vec<String>)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_sorted() {
        let res = word_frequencies("Rust, rust! Is fast; Rust is fun.");
        assert_eq!(
            res,
            vec![
                ("rust".to_string(), 3),
                ("is".to_string(), 2),
                ("fast".to_string(), 1),
                ("fun".to_string(), 1),
            ]
        );
    }

    #[test]
    fn counts_empty_and_punctuation() {
        assert_eq!(word_frequencies("   ... !!! "), vec![]);
    }

    #[test]
    fn groups_anagrams() {
        let groups = group_anagrams(&["eat", "Tea", "tan", "ate", "nat", "bat"]);
        assert_eq!(
            groups,
            vec![
                vec!["ate".to_string(), "eat".to_string(), "tea".to_string()],
                vec!["bat".to_string()],
                vec!["nat".to_string(), "tan".to_string()],
            ]
        );
        assert_eq!(group_anagrams(&[]), Vec::<Vec<String>>::new());
    }

    #[test]
    fn inverts_map() {
        let mut m = HashMap::new();
        m.insert("apple", "fruit");
        m.insert("carrot", "veg");
        m.insert("banana", "fruit");
        m.insert("pea", "veg");
        assert_eq!(
            invert_map(&m),
            vec![
                ("fruit".to_string(), vec!["apple".to_string(), "banana".to_string()]),
                ("veg".to_string(), vec!["carrot".to_string(), "pea".to_string()]),
            ]
        );
    }
}
