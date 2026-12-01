use itertools::Itertools;

advent_of_code::solution!(1);

fn line_to_id(line: &str) -> u64 {
    line.parse::<u64>().unwrap()
}

fn solve_part_1(xs: Vec<u64>) -> u64 {
    let counts = xs.iter().counts();
    counts
        .iter()
        .sorted_by(|(_, a), (_, b)| a.cmp(b))
        .rev()
        .take(3)
        .map(|(a, _)| **a)
        .product()
}

pub fn part_one(input: &str) -> Option<u64> {
    let xs: Vec<u64> = input.lines().map(line_to_id).collect();
    let result = solve_part_1(xs);
    Some(result)
}

// literally just taking the .rev() out of part 1 fml
// b.cmp(a) probably was a better way to do part 1 but never mind now
pub fn part_two(input: &str) -> Option<u64> {
    let xs: Vec<u64> = input.lines().map(line_to_id).collect();
    let counts = xs.iter().counts();
    let result = counts
        .iter()
        .sorted_by(|(_, a), (_, b)| a.cmp(b))
        .take(3)
        .map(|(a, _)| **a)
        .product();
    Some(result)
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
        assert_eq!(result, Some(193050));
    }
}
