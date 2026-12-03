use std::{env::args, error::Error, fmt::Display, fs};

use crate::{day1::Day1, day2::Day2, day3::Day3, example::Example};
mod day1;
mod day2;
mod day3;
mod example;

trait Solution {
    type Input;
    type ParseError: Error;
    type Output1: Display;
    type Output2: Display;

    fn parse(input: &str) -> Result<Self::Input, Self::ParseError>;
    fn part_1(input: &Self::Input) -> Self::Output1;
    fn part_2(input: &Self::Input) -> Self::Output2;
}

fn main() {
    let Some(day) = args().nth(1) else {
        eprintln!("usage: {} day", args().nth(0).unwrap());
        return;
    };

    let path = format!("inputs/{}", day);
    let input = match fs::read_to_string(&path) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("{}: {}", path, e);
            return;
        }
    };

    match &day[..] {
        "example" => run::<Example>(input),
        "day1" => run::<Day1>(input),
        "day2" => run::<Day2>(input),
        "day3" => run::<Day3>(input),
        _ => {
            eprintln!("unknown: {}", day);
        }
    }
}

fn run<S: Solution>(input: String) {
    let i = match S::parse(&input) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("failed to parse: {}", e);
            return;
        }
    };
    println!("part 1: {}", S::part_1(&i));
    println!("part 2: {}", S::part_2(&i));
}
