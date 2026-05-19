//! Parsing of the user's item-selection commands in interactive mode.
//!
//! Supported formats (1-based indices):
//! - `3`         → single item
//! - `1,3,5`     → comma-separated list
//! - `2-6`       → inclusive range
//!
//! All returned indices are **0-based** and guaranteed to be within
//! `0..count`.

/// Parse a selection string and return a sorted `Vec` of **0-based** indices.
///
/// # Arguments
/// * `cmd`   – The raw number string **without** the trailing action character (`r`/`d`).
/// * `count` – The number of items currently in the bin (used for bounds checking).
pub fn parse_indices(cmd: &str, count: usize) -> Vec<usize> {
    let mut indices = std::collections::BTreeSet::new();

    if cmd.contains(',') {
        // Comma-separated list: "1,3,5"
        for part in cmd.split(',') {
            let part = part.trim();
            if let Ok(n) = part.parse::<usize>() {
                let idx = n.saturating_sub(1);
                if n > 0 && idx < count {
                    indices.insert(idx);
                }
            }
        }
    } else if cmd.contains('-') {
        // Range: "2-6"
        let parts: Vec<&str> = cmd.splitn(2, '-').collect();
        if parts.len() == 2 {
            if let (Ok(start), Ok(end)) = (
                parts[0].trim().parse::<usize>(),
                parts[1].trim().parse::<usize>(),
            ) {
                for n in start..=end {
                    let idx = n.saturating_sub(1);
                    if n > 0 && idx < count {
                        indices.insert(idx);
                    }
                }
            }
        }
    } else if let Ok(n) = cmd.trim().parse::<usize>() {
        // Single number: "3"
        let idx = n.saturating_sub(1);
        if n > 0 && idx < count {
            indices.insert(idx);
        }
    }

    indices.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_index() {
        assert_eq!(parse_indices("3", 10), vec![2]);
    }

    #[test]
    fn single_index_out_of_range() {
        assert_eq!(parse_indices("11", 10), vec![]);
    }

    #[test]
    fn comma_list() {
        assert_eq!(parse_indices("1,3,5", 10), vec![0, 2, 4]);
    }

    #[test]
    fn range() {
        assert_eq!(parse_indices("2-4", 10), vec![1, 2, 3]);
    }

    #[test]
    fn range_clamped() {
        assert_eq!(parse_indices("8-12", 10), vec![7, 8, 9]);
    }

    #[test]
    fn empty_input() {
        assert_eq!(parse_indices("", 10), vec![]);
    }

    #[test]
    fn zero_index_ignored() {
        assert_eq!(parse_indices("0", 10), vec![]);
    }
}
