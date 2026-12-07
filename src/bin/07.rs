use std::collections::HashMap;

use regex::{Captures, Regex};

use crate::Location::{Between, Exact, Relative};

advent_of_code::solution!(7);

#[derive(Debug, Clone)]
struct AbsoluteLocation {
    x: i32,
    y: i32,
}

impl AbsoluteLocation {
    fn between(&self, other: &AbsoluteLocation) -> AbsoluteLocation {
        let max_x = i32::max(self.x, other.x);
        let min_x = i32::min(self.x, other.x);
        let max_y = i32::max(self.y, other.y);
        let min_y = i32::min(self.y, other.y);
        let new_x = min_x + ((max_x - min_x) / 2);
        let new_y = min_y + ((max_y - min_y) / 2);
        AbsoluteLocation { x: new_x, y: new_y }
    }
}

#[derive(Debug, Clone)]
struct RelativeLocation {
    relative_to: String,
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct BetweenLocation {
    first: String,
    second: String,
}

#[derive(Debug, Clone)]
enum Location {
    Exact(AbsoluteLocation),
    Relative(RelativeLocation),
    Between(BetweenLocation),
}

#[derive(Debug, Clone)]
struct Locations {
    locations: HashMap<String, Location>,
}

impl Locations {
    fn get_location(&self, name: &String) -> Option<AbsoluteLocation> {
        let location = self.locations.get(name)?;
        match location {
            Exact(AbsoluteLocation { x, y }) => Some(AbsoluteLocation { x: *x, y: *y }),
            Relative(RelativeLocation {
                relative_to,
                x: xd,
                y: yd,
            }) => {
                let AbsoluteLocation { x, y } = self.get_location(relative_to)?;
                let absolute_location = AbsoluteLocation {
                    x: x + xd,
                    y: y + yd,
                };
                Some(absolute_location)
            }
            Between(BetweenLocation { first, second }) => {
                let first_location = self.get_location(first)?;
                let second_location = self.get_location(second)?;
                Some(first_location.between(&second_location))
            }
        }
    }
}

fn parse_input(input: &str) -> Locations {
    let capture_get_as_i32 = |cap: &Captures, n: usize| {
        cap.get(n)
            .and_then(|x| x.as_str().parse::<i32>().ok())
            .unwrap_or_else(|| panic!("{cap:?}"))
    };

    let capture_get_as_string = |cap: &Captures, n: usize| {
        cap.get(n)
            .map(|x| String::from(x.as_str()))
            .unwrap_or_else(|| panic!("{cap:?}"))
    };

    let absolute = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let relative = Regex::new(r"(\w+) is (\+?-?\d+),(\+?-?\d+) from (\w+)").unwrap();
    let between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    let mut location_map = HashMap::new();

    for line in input.lines() {
        if let Some(cap) = absolute.captures(line) {
            let name = capture_get_as_string(&cap, 1);
            let x = capture_get_as_i32(&cap, 2);
            let y = capture_get_as_i32(&cap, 3);
            location_map.insert(name, Exact(AbsoluteLocation { x, y }));
        }

        if let Some(cap) = relative.captures(line) {
            let name = capture_get_as_string(&cap, 1);
            let x = capture_get_as_i32(&cap, 2);
            let y = capture_get_as_i32(&cap, 3);
            let relative_to = capture_get_as_string(&cap, 4);
            location_map.insert(name, Relative(RelativeLocation { relative_to, x, y }));
        }

        if let Some(cap) = between.captures(line) {
            let name = capture_get_as_string(&cap, 1);
            let first = capture_get_as_string(&cap, 2);
            let second = capture_get_as_string(&cap, 3);
            location_map.insert(name, Between(BetweenLocation { first, second }));
        }
    }

    Locations {
        locations: location_map,
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let locations = parse_input(input);
    locations
        .get_location(&String::from("SHOVEL"))
        .map(|AbsoluteLocation { x, y }| format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("10185,13797")));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
