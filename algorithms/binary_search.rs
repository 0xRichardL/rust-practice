use std::cmp::Ordering;

/// Find an index of `target` in a slice sorted in ascending order.
fn binary_search(values: &[i32], target: i32) -> Option<usize> {
    let mut low = 0;
    let mut high = values.len();

    // Search the half-open range [low, high).
    while low < high {
        let mid = low + (high - low) / 2;

        match values[mid].cmp(&target) {
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
            Ordering::Equal => return Some(mid),
        }
    }

    None
}

fn main() {
    let numbers = [1, 3, 5, 7, 9];
    println!("Index of 7: {:?}", binary_search(&numbers, 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_value() {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 7), Some(3));
    }

    #[test]
    fn returns_none_for_missing_value() {
        assert_eq!(binary_search(&[1, 3, 5], 0), None);
        assert_eq!(binary_search(&[1, 3, 5], 2), None);
        assert_eq!(binary_search(&[1, 3, 5], 6), None);
    }

    #[test]
    fn returns_none_for_empty_slice() {
        assert_eq!(binary_search(&[], 1), None);
    }

    #[test]
    fn finds_boundary_values() {
        assert_eq!(binary_search(&[1, 3, 5], 1), Some(0));
        assert_eq!(binary_search(&[1, 3, 5], 5), Some(2));
        assert_eq!(binary_search(&[1], 1), Some(0));
    }
}
