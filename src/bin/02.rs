use multiset::HashMultiSet;

advent_of_code::solution!(2);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Roygbv {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Roygbv {
    fn parse(c: char) -> Result<Roygbv, String> {
        match c {
            'r' => Ok(Roygbv::R),
            'o' => Ok(Roygbv::O),
            'y' => Ok(Roygbv::Y),
            'g' => Ok(Roygbv::G),
            'b' => Ok(Roygbv::B),
            'v' => Ok(Roygbv::V),
            _ => Err(format!("can't parse {c}")),
        }
    }

    fn index(&self) -> usize {
        let enum_index = *self as usize;
        enum_index + 1
    }

    fn distance(&self, other: &Self) -> usize {
        let this = self.index();
        let that = other.index();
        if this == that {
            6
        } else if this < that {
            that - this
        } else {
            (6 - this) + that
        }
    }
}

#[derive(Debug, Clone)]
struct WalkState {
    current: Roygbv,
    walked_steps: usize,
}

impl WalkState {
    fn walk(&mut self, to: Roygbv) -> &mut Self {
        let distance = self.current.distance(&to);
        self.walked_steps += distance;
        self.current = to;
        self
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut state = WalkState {
        current: Roygbv::R,
        walked_steps: 0,
    };
    for c in input.chars() {
        let next = Roygbv::parse(c).expect("ROYGBV to parse");
        state.walk(next);
    }
    Some(state.walked_steps as u64)
}

fn next_longest_waypoints(cur: Roygbv) -> [Roygbv; 6] {
    match cur {
        Roygbv::R => [
            Roygbv::R,
            Roygbv::V,
            Roygbv::B,
            Roygbv::G,
            Roygbv::Y,
            Roygbv::O,
        ],
        Roygbv::O => [
            Roygbv::O,
            Roygbv::R,
            Roygbv::V,
            Roygbv::B,
            Roygbv::G,
            Roygbv::Y,
        ],
        Roygbv::Y => [
            Roygbv::Y,
            Roygbv::O,
            Roygbv::R,
            Roygbv::V,
            Roygbv::B,
            Roygbv::G,
        ],
        Roygbv::G => [
            Roygbv::G,
            Roygbv::Y,
            Roygbv::O,
            Roygbv::R,
            Roygbv::V,
            Roygbv::B,
        ],
        Roygbv::B => [
            Roygbv::B,
            Roygbv::G,
            Roygbv::Y,
            Roygbv::O,
            Roygbv::R,
            Roygbv::V,
        ],
        Roygbv::V => [
            Roygbv::V,
            Roygbv::B,
            Roygbv::G,
            Roygbv::Y,
            Roygbv::O,
            Roygbv::R,
        ],
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut waypoints = HashMultiSet::new();
    for c in input.chars() {
        let waypoint = Roygbv::parse(c).expect("ROYGBV to parse");
        waypoints.insert(waypoint);
    }
    let mut state = WalkState {
        current: Roygbv::R,
        walked_steps: 0,
    };
    while !waypoints.is_empty() {
        for candidate_waypoint in next_longest_waypoints(state.current) {
            if waypoints.remove(&candidate_waypoint) {
                state.walk(candidate_waypoint);
                break;
            }
        }
    }
    Some(state.walked_steps as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index() {
        assert_eq!(Roygbv::R.index(), 1);
        assert_eq!(Roygbv::V.index(), 6);
    }

    #[test]
    fn test_distance() {
        assert_eq!(Roygbv::R.distance(&Roygbv::Y), 2);
        assert_eq!(Roygbv::B.distance(&Roygbv::G), 5);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
