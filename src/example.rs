use std::num::ParseIntError;

use crate::Solution;

pub(super) struct Example;

impl Solution for Example {
    type Input = Vec<usize>;
    type ParseError = ParseIntError;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input, Self::ParseError> {
        input.lines().map(|l| l.parse()).collect()
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        input.iter().sum()
    }

    fn part_2(input: &Self::Input) -> Self::Output2 {
        input.iter().product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &'static str = "1\n2\n3\n4";
    type S = Example;

    #[test]
    fn test_part_1() {
        assert_eq!(S::part_1(&S::parse(TEST_INPUT).unwrap()), 10);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(S::part_2(&S::parse(TEST_INPUT).unwrap()), 24);
    }
}
