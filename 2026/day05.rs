use std::{collections::HashSet, io};

#[derive(Debug, Clone, Copy, Hash)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        if !value.starts_with('[') || !value.ends_with(']') {
            panic!();
        }

        let value = &value[1..value.len() - 1];

        match value {
            "oct" => Self::Oct,
            "bksp" => Self::Backspace,
            _ if value.starts_with("*") => Self::Multiply(value[1..].parse().unwrap()),
            _ if value.starts_with("/") => Self::Divide(value[1..].parse().unwrap()),
            _ if let Some((left, right)) = value.split_once("->") => {
                Self::Replace(left.parse().unwrap(), right.parse().unwrap())
            }
            _ => Self::Append(value.parse().unwrap()),
        }
    }
}

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Self::Append(digit) => value * 10 + *digit as usize,
            Self::Multiply(operand) => value * *operand as usize,
            Self::Divide(operand) => value / *operand as usize,
            Self::Replace(a, b) => format!("{value}")
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Oct => format!("{value:o}").parse().unwrap(),
            Self::Backspace => value / 10,
        }
    }
}

type Input = Vec<Button>;

fn get_input() -> Input {
    io::stdin()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split_whitespace()
        .map(Button::from)
        .collect()
}

fn part1(input: &Input) -> usize {
    let mut set = HashSet::new();

    for button1 in input {
        for button2 in input {
            for button3 in input {
                set.insert(button3.apply(button2.apply(button1.apply(0))));
            }
        }
    }

    set.iter().sum()
}

fn part2(input: &Input) -> usize {
    fn f(input: &Input, set: &mut HashSet<usize>, value: usize) {
        if set.contains(&value) || value > 9999 {
            return;
        }

        set.insert(value);

        for button in input {
            f(input, set, button.apply(value));
        }
    }

    let mut set = HashSet::new();

    f(input, &mut set, 0);

    set.iter().sum()
}

pub fn main() {
    let input = get_input();

    let result1 = part1(&input);
    println!("Part 1: {result1}");
    let result2 = part2(&input);
    println!("Part 2: {result2}");
}
