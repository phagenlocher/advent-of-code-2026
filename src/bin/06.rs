use std::collections::HashSet;

use itertools::Itertools;
use petgraph::{algo::dijkstra, graphmap::UnGraphMap};
use rayon::iter::ParallelIterator;

advent_of_code::solution!(6);

fn parse_input(input: &str) -> UnGraphMap<u32, ()> {
    let mut edges = Vec::new();
    for line in input.lines() {
        match line.split("-").collect::<Vec<_>>()[..] {
            [p1, p2] => {
                let a = p1.parse::<u32>().unwrap();
                for b in p2.split(",").map(|n| n.parse::<u32>().unwrap()) {
                    edges.push((a, b))
                }
            }
            _ => panic!("{line}"),
        }
    }
    UnGraphMap::from_edges(edges)
}

pub fn part_one(input: &str) -> Option<u64> {
    let g = parse_input(input);
    let outer_nodes: HashSet<_> = g
        .nodes()
        .filter_map(|node| {
            if g.neighbors(node).count() == 2 {
                Some(node)
            } else {
                None
            }
        })
        .collect();
    let center_node = g.par_nodes().find_any(|node| {
        let distances = dijkstra(&g, *node, None, |_| 1);
        outer_nodes
            .iter()
            .map(|outer_node| distances.get(outer_node))
            .all_equal()
    });
    center_node.map(|node| node as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
