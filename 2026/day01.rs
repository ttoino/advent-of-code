use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    io,
};

type Input = HashMap<usize, usize>;

fn get_input() -> Input {
    let mut counter: HashMap<usize, usize> = HashMap::new();

    io::stdin()
        .lines()
        .flatten()
        .flat_map(|l| l.parse())
        .for_each(|id| {
            counter
                .entry(id)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        });

    counter
}

fn part1(input: &Input) -> usize {
    let mut sorted = input
        .into_iter()
        .map(|(k, v)| (v, *k))
        .collect::<BinaryHeap<_>>();

    sorted.pop().unwrap().1 * sorted.pop().unwrap().1 * sorted.pop().unwrap().1
}

fn part2(input: &Input) -> usize {
    let mut sorted = input
        .into_iter()
        .map(|(k, v)| Reverse((v, *k)))
        .collect::<BinaryHeap<_>>();

    sorted.pop().unwrap().0 .1 * sorted.pop().unwrap().0 .1 * sorted.pop().unwrap().0 .1
}

pub fn main() {
    let input = get_input();

    let result1 = part1(&input);
    println!("Part 1: {result1}");
    let result2 = part2(&input);
    println!("Part 2: {result2}");
}
