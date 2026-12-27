//! # basics3 — Shadowing, loops & labels
//!
//! Reference solution.

pub fn parse_celsius(input: &str) -> f64 {
    let input = input.trim();
    let input = input.strip_suffix(['C', 'c']).unwrap_or(input);
    let input: f64 = input.parse().unwrap();
    input
}

pub fn find_first_negative(grid: &[[i32; 4]]) -> Option<(usize, usize)> {
    let mut found = None;
    'outer: for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v < 0 {
                found = Some((r, c));
                break 'outer;
            }
        }
    }
    found
}

pub fn collatz_steps(n: u64) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_temperatures() {
        assert_eq!(parse_celsius("  21.5C "), 21.5);
        assert_eq!(parse_celsius("-3c"), -3.0);
        assert_eq!(parse_celsius("100"), 100.0);
    }

    #[test]
    fn finds_negative() {
        let grid = [[1, 2, 3, 4], [5, 6, -7, 8], [-9, 0, 0, 0]];
        assert_eq!(find_first_negative(&grid), Some((1, 2)));
        assert_eq!(find_first_negative(&[[1, 1, 1, 1]]), None);
        assert_eq!(find_first_negative(&[]), None);
    }

    #[test]
    fn collatz() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }
}
