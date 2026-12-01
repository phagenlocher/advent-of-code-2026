use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn solve(input: &str, reversed: bool) -> Option<u64> {
    let mut count_map: HashMap<u64, u64> = HashMap::new();
    for line in input.split("\n") {
        if line.is_empty() {
            continue;
        }
        let value = line.parse::<u64>().expect("can't parse input");
        count_map.entry(value).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut count_vec: Vec<(u64, u64)> = count_map.into_iter().collect();
    count_vec.sort_by(|a, b| {
        if reversed {
            a.1.cmp(&b.1)
        } else {
            b.1.cmp(&a.1)
        }
    });
    if let [a, b, c, ..] = count_vec[..] {
        Some(a.0 * b.0 * c.0)
    } else {
        None
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, false)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
