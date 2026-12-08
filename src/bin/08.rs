use itertools::Itertools;

advent_of_code::solution!(8);

struct Generator {
    content: String,
    step: usize,
}

impl Generator {
    fn new(seed: String) -> Self {
        Generator {
            content: seed,
            step: 1,
        }
    }

    fn step(&mut self) {
        let end: String = self
            .content
            .chars()
            .dropping(self.step - 1)
            .take(self.step)
            .collect();
        self.content.extend(end.chars().rev());
        self.step += 1;
    }

    fn get_from(&self, offset: usize, length: usize) -> Option<String> {
        let offset = offset - 1;
        if self.content.chars().count() >= offset + length {
            Some(self.content.chars().dropping(offset).take(length).collect())
        } else {
            None
        }
    }
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().trim_prefix("Seed: ");
    let start = lines
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse::<usize>()
        .unwrap();
    (String::from(seed), start, length)
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    let mut generator = Generator::new(seed);
    loop {
        let result = generator.get_from(start, length);
        if result.is_some() {
            return result;
        } else {
            generator.step();
        }
    }
}

pub fn part_two(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    let new_start = start + 100000000000000;
    let mut generator = Generator::new(seed);
    loop {
        let result = generator.get_from(new_start, length);
        if result.is_some() {
            return result;
        } else {
            generator.step();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("dceacbed")));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("edebcaac")));
    }
}
