use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(2);

fn run_cycle<'a>(cycle: &mut impl Iterator<Item = &'a char>, c: &char, count: u64) -> u64 {
    let next = cycle.next().unwrap();
    if c == next {
        count
    } else {
        run_cycle(cycle, c, count + 1)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let chars = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut chain = chars.iter().cycle();
    chain.next(); // roll one space over to stop it from immediately matching to the same char
    let instructions = input.chars();
    let mut count: u64 = 0;
    for c in instructions {
        // start count at 1 to account for travelling one space before comparison - next to run iter.next to retrieve the next char in the cycle
        let new_count = run_cycle(&mut chain, &c, 1);
        count += new_count;
    }
    Some(count)
}

fn move_robot(
    current_pos: char,
    remaining: &mut HashMap<char, usize>,
    travelled_dist: u64,
    processed: usize,
    len: usize,
) -> u64 {
    let prefs = match current_pos {
        'r' => ['r', 'v', 'b', 'g', 'y', 'o'],
        'o' => ['o', 'r', 'v', 'b', 'g', 'y'],
        'y' => ['y', 'o', 'r', 'v', 'b', 'g'],
        'g' => ['g', 'y', 'o', 'r', 'v', 'b'],
        'b' => ['b', 'g', 'y', 'o', 'r', 'v'],
        'v' => ['v', 'b', 'g', 'y', 'o', 'r'],
        _ => panic!("unrecognised char"),
    };
    let mut pref_iter = prefs.iter();
    let mut next_char: Option<char> = None;
    let mut dist_to_add: u64 = 6;
    while let Some(c) = pref_iter.next()
        && next_char.is_none()
    {
        let left = remaining.get(c).unwrap_or(&0);
        if left != &0 {
            next_char = Some(*c);
            remaining.entry(*c).and_modify(|v| *v -= 1);
        } else {
            dist_to_add -= 1;
        }
    }
    let total_travel = travelled_dist + dist_to_add;
    if processed == len {
        total_travel
    } else {
        move_robot(
            next_char.unwrap(),
            remaining,
            total_travel,
            processed + 1,
            len,
        )
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let total = input.len();
    let mut available = input.chars().counts();
    let current_pos = 'r';
    let dist = move_robot(current_pos, &mut available, 0, 0, total);
    Some(dist)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_two_a() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_b() {
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_c() {
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_d() {
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }

    #[test]
    fn test_part_one_a() {
        let result = part_one("roygbv");
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_b() {
        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_c() {
        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }
}
