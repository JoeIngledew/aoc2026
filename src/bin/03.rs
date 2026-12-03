use std::collections::{HashMap, HashSet};

use advent_of_code::Coord2D;

advent_of_code::solution!(3);

pub fn get_map(input: &str) -> (HashMap<Coord2D, bool>, HashSet<Coord2D>, usize, usize) {
    let mut map: HashMap<Coord2D, bool> = HashMap::new();
    let mut tree_coords: HashSet<Coord2D> = HashSet::new();
    let mut max_x: usize = 0;
    let mut max_y: usize = 0;
    for (y, line) in input.lines().enumerate() {
        max_y = y;
        max_x = line.len() - 1;
        for (x, cell) in line.char_indices() {
            let coord = Coord2D::new(x, y);
            if cell == '#' {
                map.entry(coord).insert_entry(true);
                tree_coords.insert(coord);
            } else if cell == '.' {
                map.entry(coord).insert_entry(false);
            }
        }
    }
    (map, tree_coords, max_x, max_y)
}

pub fn part_one(input: &str) -> Option<u64> {
    let (map, tree_coords, max_x, max_y) = get_map(input);
    let mut count_squares: u64 = 0;
    for coord in tree_coords {
        let mut curr_diag = 1usize;
        while coord.x + curr_diag <= max_x && coord.y + curr_diag <= max_y {
            let pos1 = Coord2D::new(coord.x + curr_diag, coord.y);
            let pos2 = Coord2D::new(coord.x, coord.y + curr_diag);
            let pos3 = Coord2D::new(coord.x + curr_diag, coord.y + curr_diag);
            if map.get(&pos1).is_some_and(|x| *x)
                && map.get(&pos2).is_some_and(|x| *x)
                && map.get(&pos3).is_some_and(|x| *x)
            {
                count_squares += 1
            }
            curr_diag += 1;
        }
    }
    Some(count_squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_, trees, _, _) = get_map(input);
    let mut squares = 0u64;
    for tree in &trees {
        let possible_second_corners = trees.iter().filter(|t| t.x > tree.x && t.y >= tree.y);
        for c in possible_second_corners {
            let dist_x = tree.x.abs_diff(c.x);
            let dist_y = tree.y.abs_diff(c.y);
            if c.x >= dist_y {
                let point_3 = Coord2D::new(c.x - dist_y, c.y + dist_x);
                if trees.contains(&point_3) && point_3.x >= dist_x && point_3.y >= dist_y {
                    let point_4 = Coord2D::new(point_3.x - dist_x, point_3.y - dist_y);
                    if trees.contains(&point_4) {
                        squares += 1;
                    }
                }
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_a() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_b() {
        let result = part_one(&advent_of_code::template::read_extra_file(
            "examples",
            "03_example2",
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_c() {
        let result = part_one(&advent_of_code::template::read_extra_file(
            "examples",
            "03_example3",
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two_a() {
        let result = part_two(&advent_of_code::template::read_extra_file(
            "examples",
            "03_example4",
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two_b() {
        let result = part_two(&advent_of_code::template::read_extra_file(
            "examples",
            "03_example5",
        ));
        assert_eq!(result, Some(196));
    }

    #[test]
    fn test_part_two_c() {
        let result = part_two(&advent_of_code::template::read_extra_file(
            "examples",
            "03_example6",
        ));
        assert_eq!(result, Some(6));
    }
}
