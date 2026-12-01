use std::{collections::HashMap, num::ParseIntError};

use crate::Solution;

pub(super) struct Day1;

impl Solution for Day1 {
    type Input = Vec<usize>;
    type ParseError = ParseIntError;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input, Self::ParseError> {
        input.lines().map(|l| l.parse()).collect()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut c: Vec<_> = counts(input).into_iter().collect();
        c.sort_by_key(|(_, v)| *v);
        c.into_iter().map(|(k, _)| k).rev().take(3).product()
    }

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let mut c: Vec<_> = counts(input).into_iter().collect();
        c.sort_by_key(|(_, v)| *v);
        c.into_iter().map(|(k, _)| k).take(3).product()
    }
}

fn counts(ns: &[usize]) -> HashMap<usize, usize> {
    let mut c = HashMap::new();
    for n in ns {
        *c.entry(*n).or_default() += 1;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &'static str = concat!(
        "57\n", "57\n", "55\n", "57\n", "76\n", "78\n", "57\n", "45\n", "43\n", "78\n", "43\n",
        "76\n", "43\n", "78\n", "57\n", "45\n", "57\n", "76\n", "43\n", "43\n", "76\n",
    );
    type S = Day1;

    #[test]
    fn test_part_1() {
        assert_eq!(S::part_1(&S::parse(TEST_INPUT).unwrap()), 186276);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(S::part_2(&S::parse(TEST_INPUT).unwrap()), 193050);
    }
}
