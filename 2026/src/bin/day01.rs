use std::collections::HashMap;

use aoc_2026::{Part, load_input, parse_part};

const DAY: &str = "day01";

fn main() {
    let part = parse_part().unwrap();
    match part {
        Part::Part1 => part1(load_input(DAY)),
        Part::Part2 => part2(load_input(DAY)),
    }
}

fn part1(input: Vec<String>) {
    let ids = parse_ids(input);
    let id_counts = count_common_ids(ids);
    let top_3_common_counts = find_n_most_common_ids(3, id_counts);

    println!("Multiplication of most common counts = {}", calculate_result_of_n_ids(top_3_common_counts));
}

fn part2(input: Vec<String>) {
    let ids = parse_ids(input);
    let id_counts = count_common_ids(ids);
    let top_3_uncommon_counts = find_n_least_common_ids(3, id_counts);

    println!("Multiplication of most common counts = {}", calculate_result_of_n_ids(top_3_uncommon_counts));
}

fn parse_ids(input: Vec<String>) -> Vec<u128> {
    input
        .iter()
        .map(|value| value.parse::<u128>().expect("Wasn't a number"))
        .collect()
}

fn count_common_ids(ids: Vec<u128>) -> HashMap<u128, u128> {
    let mut result: HashMap<u128, u128> = HashMap::new();
    ids.iter().for_each(|id| {
        result
            .entry(*id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    });

    return result;
}

fn find_n_most_common_ids(n: usize, id_counts: HashMap<u128, u128>) -> Vec<(u128, u128)> {
    let mut entries: Vec<(u128, u128)> = id_counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    return entries.into_iter().take(n).collect();
}

fn find_n_least_common_ids(n: usize, id_counts: HashMap<u128, u128>) -> Vec<(u128, u128)> {
    let mut entries: Vec<(u128, u128)> = id_counts.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    return entries.into_iter().take(n).collect();
}

fn calculate_result_of_n_ids(n_most_common_ids: Vec<(u128, u128)>) -> u128 {
    n_most_common_ids
        .into_iter()
        .fold(1, |acc, (id, _)| acc * id)
}

