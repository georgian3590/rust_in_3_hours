//! # lifetimes3 — A borrowing `Iterator` where items outlive the iterator ★
//!
//! Reference solution.

pub struct StrSplit<'a, 'd> {
    remainder: Option<&'a str>,
    delim: &'d str,
}

impl<'a, 'd> StrSplit<'a, 'd> {
    pub fn new(haystack: &'a str, delim: &'d str) -> Self {
        Self {
            remainder: Some(haystack),
            delim,
        }
    }
}

impl<'a, 'd> Iterator for StrSplit<'a, 'd> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        let remainder = self.remainder.as_mut()?;
        if let Some(pos) = remainder.find(self.delim) {
            let head = &remainder[..pos];
            *remainder = &remainder[pos + self.delim.len()..];
            Some(head)
        } else {
            self.remainder.take()
        }
    }
}

pub fn until_delim<'a>(haystack: &'a str, delim: &str) -> &'a str {
    StrSplit::new(haystack, delim).next().expect("StrSplit always yields at least once")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_splitting() {
        let parts: Vec<_> = StrSplit::new("a,b,c", ",").collect();
        assert_eq!(parts, vec!["a", "b", "c"]);
    }

    #[test]
    fn trailing_and_consecutive_delimiters() {
        assert_eq!(StrSplit::new("a,,b,", ",").collect::<Vec<_>>(), vec!["a", "", "b", ""]);
        assert_eq!(StrSplit::new("", ",").collect::<Vec<_>>(), vec![""]);
        assert_eq!(StrSplit::new("abc", "::").collect::<Vec<_>>(), vec!["abc"]);
    }

    #[test]
    fn utf8_delimiter() {
        assert_eq!(
            StrSplit::new("héllo🦀wörld🦀!", "🦀").collect::<Vec<_>>(),
            vec!["héllo", "wörld", "!"]
        );
    }

    #[test]
    fn items_outlive_iterator_and_delimiter() {
        let text = String::from("one::two::three");
        let first;
        {
            let delim = String::from("::");
            let mut it = StrSplit::new(&text, &delim);
            first = it.next().unwrap();
            // both `it` and `delim` drop here!
        }
        assert_eq!(first, "one");
    }

    #[test]
    fn until_delim_helper() {
        let s = String::from("key=value");
        let k;
        {
            let eq = String::from("=");
            k = until_delim(&s, &eq);
        }
        assert_eq!(k, "key");
    }
}
