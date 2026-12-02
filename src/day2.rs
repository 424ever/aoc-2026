use std::{cell::LazyCell, collections::HashMap, ops::Sub};

use crate::Solution;

pub(super) struct Day2;

const CHAR_MAP: LazyCell<HashMap<char, usize>> =
    LazyCell::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

impl Solution for Day2 {
    type Input = Vec<usize>;
    type ParseError = !;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input, Self::ParseError> {
        Ok(input
            .chars()
            .filter_map(|c| CHAR_MAP.get(&c).copied())
            .collect())
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        total(input)
    }

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let mut input = input.to_vec();
        input.sort_by(|&a, &b| dist(0, b).cmp(&dist(0, a)));
        total(&input)
    }
}

fn total(program: &[usize]) -> usize {
    let mut cur = 0;
    let mut sum = 0;

    for &v in program {
        sum += dist(cur, v);
        cur = v;
    }

    sum
}

fn dist(from: usize, to: usize) -> usize {
    to.checked_signed_diff(from)
        .unwrap()
        .sub(1)
        .rem_euclid(CHAR_MAP.len() as isize) as usize
        + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    type S = Day2;

    #[test]
    fn test_part_1() {
        assert_eq!(S::part_1(&S::parse("roygbv").unwrap()), 11);
        assert_eq!(S::part_1(&S::parse("vbgyor").unwrap()), 30);
        assert_eq!(S::part_1(&S::parse("vvvvvv").unwrap()), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(S::part_2(&S::parse("vrvbvg").unwrap()), 33);
        assert_eq!(S::part_2(&S::parse("groovyyoyo").unwrap()), 55);
        assert_eq!(S::part_2(&S::parse("roygbvroygbvroygbv").unwrap()), 103);
    }
}
