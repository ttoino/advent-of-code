use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Err(()),
            _ => panic!("Unknown color"),
        }
    }

    type Error = ();
}

type Barcode = Vec<Option<Color>>;
type Input = Vec<Barcode>;

fn get_input() -> Input {
    io::stdin()
        .lines()
        .map(|l| {
            l.unwrap()
                .chars()
                .map(|c| Color::try_from(c).ok())
                .collect()
        })
        .collect()
}

fn solve(barcode: &Barcode) -> usize {
    'outer: for colors in 1.. {
        let mut small_barcode = vec![None; colors];

        'inner: for (i, color) in barcode.iter().enumerate() {
            if color.is_none() {
                continue 'inner;
            }

            let small_color = small_barcode[i % colors];

            if small_color.is_some() && *color != small_barcode[i % colors] {
                continue 'outer;
            }

            small_barcode[i % colors] = *color;
        }

        return colors;
    }

    0
}

fn part1(input: &Input) -> usize {
    input.iter().map(solve).sum()
}

fn part2(input: &Input) -> usize {
    solve(&input.iter().fold(vec![], |mut v1, v2| {
        v1.extend(v2);
        v1
    }))
}

pub fn main() {
    let input = get_input();

    let result1 = part1(&input);
    println!("Part 1: {result1}");
    let result2 = part2(&input);
    println!("Part 2: {result2}");
}
