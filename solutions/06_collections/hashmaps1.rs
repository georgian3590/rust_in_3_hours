//! # hashmaps1 — The entry API and deterministic grouping
//!
//! Reference solution.

use std::collections::HashMap;

pub fn word_frequencies(text: &str) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for raw in text.split_whitespace() {
        let cleaned = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if !cleaned.is_empty() {
            *counts.entry(cleaned).or_insert(0) += 1;
        }
    }
    let mut items: Vec<(String, usize)> = counts.into_iter().collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    items
}

pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<Vec<char>, Vec<String>> = HashMap::new();
    for &w in words {
        let lower = w.to_lowercase();
        let mut key: Vec<char> = lower.chars().collect();
        key.sort_unstable();
        groups.entry(key).or_default().push(lower);
    }
    let mut out: Vec<Vec<String>> = groups
        .into_values()
        .map(|mut g| {
            g.sort();
            g
        })
        .collect();
    out.sort_by(|a, b| a[0].cmp(&b[0]));
    out
}

pub fn invert_map(input: &HashMap<&str, &str>) -> Vec<(String, Vec<String>)> {
    let mut inverted: HashMap<String, Vec<String>> = HashMap::new();
    for (&k, &v) in input {
        inverted
            .entry(v.to_string())
            .or_default()
            .push(k.to_string());
    }
    let mut out: Vec<(String, Vec<String>)> = inverted
        .into_iter()
        .map(|(cat, mut items)| {
            items.sort();
            (cat, items)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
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
