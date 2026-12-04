use std::io;

type Input = Vec<Vec<bool>>;

fn get_input() -> Input {
    io::stdin()
        .lines()
        .map(|l| l.unwrap().chars().map(|c| c == '#').collect())
        .collect()
}

fn part1(input: &Input) -> usize {
    let mut count = 0;

    for (y, line) in input.iter().enumerate() {
        for (x, tile) in line.iter().enumerate() {
            if !tile {
                continue;
            }

            for (other_y, other_line) in input.iter().enumerate().skip(y + 1) {
                let distance = other_y - y;
                let other_x = x + distance;

                if other_line[x]
                    && line.get(other_x).map_or_default(|tile| *tile)
                    && other_line.get(other_x).map_or_default(|tile| *tile)
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &Input) -> usize {
    let mut count = 0;

    for (y, line) in input.iter().enumerate() {
        for (x, tile) in line.iter().enumerate() {
            if !tile {
                continue;
            }

            for (other_y, other_line) in input.iter().enumerate().skip(y + 1) {
                let distance_y = other_y - y;

                for (other_x, other_tile) in other_line.iter().enumerate().skip(x) {
                    let distance_x = other_x - x;

                    if *other_tile
                        && let Some(y1) = y.checked_sub(distance_x)
                        && input.get(y1).map_or_default(|line| {
                            line.get(x + distance_y).map_or_default(|tile| *tile)
                        })
                        && let Some(y2) = other_y.checked_sub(distance_x)
                        && input.get(y2).map_or_default(|line| {
                            line.get(other_x + distance_y).map_or_default(|tile| *tile)
                        })
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

pub fn main() {
    let input = get_input();

    let result1 = part1(&input);
    println!("Part 1: {result1}");
    let result2 = part2(&input);
    println!("Part 2: {result2}");
}
