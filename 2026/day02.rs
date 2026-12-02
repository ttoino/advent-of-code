use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Unknown color"),
        }
    }
}

type Input = Vec<Color>;

fn get_input() -> Input {
    io::stdin()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .chars()
        .map(Color::from)
        .collect()
}

fn part1(input: &Input) -> usize {
    let mut position = Color::Red;
    let mut offset: usize = 0;

    for color in input {
        if *color <= position {
            offset += 1;
        }

        position = *color;
    }

    offset * 6 + position as usize
}

fn part2(mut input: Input) -> usize {
    input.sort_by_key(|c| (6 - *c as usize).rem_euclid(6));

    part1(&input)
}

pub fn main() {
    let input = get_input();

    let result1 = part1(&input);
    println!("Part 1: {result1}");
    let result2 = part2(input);
    println!("Part 2: {result2}");
}
