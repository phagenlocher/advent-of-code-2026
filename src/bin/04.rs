use itertools::Itertools;

advent_of_code::solution!(4);

fn windows(text: &str, n: usize) -> Vec<&str> {
    let mut idx = 0;
    let mut results = Vec::new();
    let len = text.chars().count();
    loop {
        let next_idx = usize::min(len, idx + n);
        let window = &text[idx..next_idx];
        results.push(window);
        if next_idx >= len {
            break;
        }
        idx = next_idx;
    }
    results
}

fn match_two_segments(segment1: &str, segment2: &str) -> bool {
    segment1
        .chars()
        .zip(segment2.chars())
        .all(|(c1, c2)| c1 == c2 || c1 == '?' || c2 == '?')
}

fn match_barcode_segments(barcode_segments: Vec<&str>) -> bool {
    for (i, b1) in barcode_segments.iter().enumerate() {
        for (j, b2) in barcode_segments.iter().enumerate() {
            if i != j {
                if !match_two_segments(b1, b2) {
                    return false;
                }
            }
        }
    }
    true
}

fn solve_barcode(barcode: &str) -> usize {
    let len = barcode.chars().count();
    for i in 1..len {
        let segments = windows(&barcode, i);
        if match_barcode_segments(segments) {
            return i;
        }
    }
    len
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut result = 0;
    for line in input.lines() {
        result += solve_barcode(line)
    }
    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut barcode = String::new();
    for line in input.lines() {
        barcode.extend(line.chars());
    }
    Some(solve_barcode(&barcode) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows() {
        let result = windows("abcdefg", 3);
        assert_eq!(result, vec!["abc", "def", "g"]);
    }

    #[test]
    fn test_barcodes() {
        let result = solve_barcode("o??v???y");
        assert_eq!(result, 5);
    }
}
