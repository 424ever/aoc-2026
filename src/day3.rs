use std::{collections::HashSet, num::ParseIntError};

use crate::Solution;

pub(super) struct Day3;

impl Solution for Day3 {
    type Input = HashSet<(usize, usize)>;
    type ParseError = ParseIntError;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input, Self::ParseError> {
        Ok(input
            .lines()
            .enumerate()
            .flat_map(|(i, l)| l.char_indices().map(move |(ic, c)| (i, ic, c)))
            .filter_map(|(l, c, ch)| (ch == '#').then_some((l, c)))
            .collect())
    }

    fn part_1(input: &Self::Input) -> Self::Output1 {
        input.iter().map(|&p| squares_start_here(input, p)).sum()
    }

    fn part_2(input: &Self::Input) -> Self::Output2 {
        input
            .iter()
            .map(|&p| rotated_squares_start_here(input, p))
            .sum()
    }
}

fn squares_start_here(trees: &HashSet<(usize, usize)>, pos: (usize, usize)) -> usize {
    trees
        .iter()
        .filter(|t| t.0 == pos.0 && t.1 > pos.1)
        .filter(|t| {
            let len = t.1 - pos.1;
            trees.contains(&(pos.0 + len, pos.1)) && trees.contains(&(pos.0 + len, pos.1 + len))
        })
        .count()
}

fn rotated_squares_start_here(trees: &HashSet<(usize, usize)>, pos: (usize, usize)) -> usize {
    trees
        .iter()
        .filter(|t| t.0 >= pos.0 && t.1 > pos.1)
        .filter(|t| {
            let xoff = t.1 - pos.1;
            let yoff = t.0 - pos.0;

            let y1 = t.0 + xoff;
            let Some(x1) = t.1.checked_sub(yoff) else {
                return false;
            };

            let y2 = pos.0 + xoff;
            let Some(x2) = pos.1.checked_sub(yoff) else {
                return false;
            };

            trees.contains(&(y1, x1)) && trees.contains(&(y2, x2))
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    type S = Day3;

    #[test]
    fn test_part_1() {
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    "#...#\n", ".....\n", ".....\n", ".....\n", "#...#\n",
                ))
                .unwrap()
            ),
            1
        );
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    ".#..#\n", ".....\n", ".....\n", ".#..#\n", ".....\n",
                ))
                .unwrap()
            ),
            1
        );
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    ".....\n", ".....\n", ".##..\n", ".##..\n", ".....\n",
                ))
                .unwrap()
            ),
            1
        );
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    "#.###\n", ".##.#\n", "##.##\n", ".#.#.\n", ".##.#\n",
                ))
                .unwrap()
            ),
            1
        );

        assert_eq!(
            S::part_1(&S::parse(concat!("#..#\n", ".##.\n", ".##.\n", "#..#\n",)).unwrap()),
            2
        );
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    "#...#\n", ".....\n", "..#.#\n", ".....\n", "#.#.#\n",
                ))
                .unwrap()
            ),
            2
        );
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    "#...#..\n",
                    ".......\n",
                    "..#...#\n",
                    ".......\n",
                    "#...#..\n",
                    ".......\n",
                    "..#...#\n",
                ))
                .unwrap()
            ),
            2
        );
        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    ".##..\n", ".##.#\n", ".....\n", "#.##.\n", "..##.\n",
                ))
                .unwrap()
            ),
            2
        );

        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    "#.#.#\n", ".....\n", "#.#.#\n", ".....\n", "#.#.#\n",
                ))
                .unwrap()
            ),
            5
        );

        assert_eq!(
            S::part_1(
                &S::parse(concat!(
                    "#####\n", "#####\n", "#####\n", "#####\n", "#####\n",
                ))
                .unwrap()
            ),
            30
        );
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "#...#\n", ".....\n", ".....\n", ".....\n", "#...#\n",
                ))
                .unwrap()
            ),
            1
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    ".#...\n", "....#\n", ".....\n", "#....\n", "...#.\n",
                ))
                .unwrap()
            ),
            1
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "..#..\n", ".....\n", "#...#\n", ".....\n", "..#..\n",
                ))
                .unwrap()
            ),
            1
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "....#..\n",
                    ".......\n",
                    "#......\n",
                    ".......\n",
                    "......#\n",
                    ".......\n",
                    "..#....\n",
                ))
                .unwrap()
            ),
            1
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "#..#..#\n",
                    ".......\n",
                    ".......\n",
                    "#..#..#\n",
                    ".......\n",
                    ".......\n",
                    "#..#..#\n",
                ))
                .unwrap()
            ),
            6
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "..#....\n",
                    "....#..\n",
                    ".#....#\n",
                    "...#...\n",
                    "#....#.\n",
                    "..#....\n",
                    "....#..\n",
                ))
                .unwrap()
            ),
            6
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "#.###\n", ".##.#\n", "##.##\n", ".#.#.\n", ".##.#\n",
                ))
                .unwrap()
            ),
            5
        );

        assert_eq!(
            S::part_2(
                &S::parse(concat!(
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                ))
                .unwrap()
            ),
            196
        );
    }
}
