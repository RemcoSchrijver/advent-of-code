use std::collections::HashMap;

use aoc_2026::{Part, load_input, parse_part};

const DAY: &str = "day02";

fn main() {
    let part = parse_part().unwrap();
    match part {
        Part::Part1 => part1(load_input(DAY)),
        Part::Part2 => part2(load_input(DAY)),
    }
}

fn part1(input: Vec<String>) {
    let instructions = parse_instructions(input);
    let mut total_distance = 0;

    for i in 0..(instructions.len() - 1) {
        total_distance += distance_between_two_colors(instructions[i], instructions[i + 1]);
    }

    println!(
        "Total distance that the robot travelled is: {}",
        total_distance
    );
}

fn part2(input: Vec<String>) {
    let instructions = parse_instructions(input);
    let greedy_instructions = greedy_instruction_ordering(instructions);
    let mut total_distance = 0;

    for i in 0..(greedy_instructions.len() - 1) {
        total_distance +=
            distance_between_two_colors(greedy_instructions[i], greedy_instructions[i + 1]);
    }

    println!(
        "Total distance that the robot travelled is: {}",
        total_distance
    );
}

const START_CHAR: char = 'r';

fn parse_instructions(input: Vec<String>) -> Vec<char> {
    if input.len() != 1 {
        panic!("Didn't expect input to not be just a single line");
    } else {
        let mut result: Vec<char> = input.first().expect("No line?").chars().collect();
        result.insert(0, START_CHAR);
        return result;
    }
}

const COLOR_ARRAY: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn distance_between_two_colors(a: char, b: char) -> usize {
    let offset = COLOR_ARRAY
        .iter()
        .position(|value| *value == a)
        .expect("What character are you trying to find, because this one ain't here?");
    let mut distance = 0;
    if a == b {
        distance = 6;
    } else {
        loop {
            if COLOR_ARRAY[(offset + distance) % COLOR_ARRAY.len()] == b {
                break;
            } else {
                distance += 1;
            }
        }
    }
    return distance;
}

fn greedy_instruction_ordering(instructions: Vec<char>) -> Vec<char> {
    let mut char_counts: HashMap<char, u128> = HashMap::new();
    instructions.into_iter().for_each(|c| {
        char_counts
            .entry(c)
            .and_modify(|value| *value += 1)
            .or_insert(1);
    });

    let mut current_char = START_CHAR;
    let mut new_order = Vec::new();
    loop {
        if char_counts.len() == 0 {
            break;
        }
        new_order.push(current_char);
        match char_counts.get(&current_char) {
            Some(val) => {
                if *val == 0 {
                    char_counts.remove(&current_char);
                    match find_furthest_next_char(current_char, char_counts.keys().collect()) {
                        Some(c) => current_char = c,
                        None => break,
                    }

                    char_counts.entry(current_char).and_modify(|val| *val -= 1);
                } else {
                    char_counts.entry(current_char).and_modify(|val| *val -= 1);
                }
            }
            None => {
                match find_furthest_next_char(current_char, char_counts.keys().collect()) {
                    Some(c) => current_char = c,
                    None => break,
                }
                char_counts.entry(current_char).and_modify(|val| *val -= 1);
            }
        }
    }
    // Stupid thing because I added the start char above already
    new_order.remove(0);
    return new_order;
}

fn find_furthest_next_char(current_char: char, remaining_chars: Vec<&char>) -> Option<char> {
    let mut max_distance_char = (0, '0');
    remaining_chars.into_iter().for_each(|c| {
        let distance = distance_between_two_colors(current_char, *c);
        if distance > max_distance_char.0 {
            max_distance_char = (distance, *c);
        }
    });
    if max_distance_char.1 == '0' {
        return None;
    }
    return Some(max_distance_char.1);
}
