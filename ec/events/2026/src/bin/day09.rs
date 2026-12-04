use std::collections::HashMap;

use ec_quest_2026::{Part, parse_num_from_field_with_equals_split};
use ec_quest_2026::{load_input, parse_part};

const DAY: &str = "day09";

fn main() {
    let part = parse_part().unwrap();
    match part {
        Part::Part1 => part1(load_input(DAY, part)),
        Part::Part2 => {
            part2(load_input(DAY, part));
        }
        Part::Part3 => {
            part3(load_input(DAY, part));
        }
    }
}

fn part1(input: Vec<String>) {
    let seconds_to_limits_for_plants: Vec<u128> = input
        .iter()
        .map(|line| {
            let (id, growth, limit) = parse_line(line);
            let mut plant = Plant {
                id: id,
                growth: growth,
                elements: 0,
                branches: HashMap::from([(0, 1)]),
            };
            plant.count_growth_seconds_for_limit(limit)
        })
        .collect();

    println!(
        "growth seconds per plant: {:?}",
        seconds_to_limits_for_plants
    );
    println!(
        "Total seconds for growth: {}",
        seconds_to_limits_for_plants.iter().sum::<u128>()
    );
}

fn part2(input: Vec<String>) {
    let seconds_to_limits_for_plants: Vec<u128> = input
        .iter()
        .map(|line| {
            let (id, growth, limit) = parse_line(line);
            let mut plant = Plant {
                id: id,
                growth: growth,
                elements: 0,
                branches: HashMap::from([(0, 1)]),
            };
            plant.count_growth_seconds_for_leaf_limit(limit)
        })
        .collect();

    println!(
        "growth seconds per plant: {:?}",
        seconds_to_limits_for_plants
    );
    println!(
        "Total seconds for growth: {}",
        seconds_to_limits_for_plants.iter().sum::<u128>()
    );
}

fn part3(_input: Vec<String>) {
    println!("Not implemented");
}

fn parse_line(line: &str) -> (u128, u128, u128) {
    let splits: Vec<&str> = line.split(", ").collect();
    (
        parse_num_from_field_with_equals_split(Some(splits[0])),
        parse_num_from_field_with_equals_split(Some(splits[1])),
        parse_num_from_field_with_equals_split(Some(splits[2])),
    )
}

struct Plant {
    id: u128,
    growth: u128,
    elements: u128,
    // Keeps track of branch lengths and their counts
    branches: HashMap<u128, u128>,
}

impl Plant {
    fn count_growth_seconds_for_limit(&mut self, limit: u128) -> u128 {
        let mut seconds = 0;
        while self.elements < limit {
            seconds += 1;
            let mut new_branch_count = HashMap::new();
            self.branches.iter().for_each(|(length, branch_count)| {
                if length + 1 >= self.growth {
                    let new_one_sized_branches = *branch_count;
                    let halved_branches = *branch_count * 2;
                    let elements_after_split = *branch_count * 2;

                    if *length / 2 == 1 {
                        new_branch_count.insert(1, new_one_sized_branches + halved_branches);
                    } else {
                        new_branch_count.insert(1, new_one_sized_branches);
                        new_branch_count.insert(*length / 2, halved_branches);
                    }

                    self.elements += elements_after_split;
                } else {
                    new_branch_count.insert(length + 1, *branch_count);
                    self.elements += *branch_count;
                }
            });
            self.branches = new_branch_count;
        }

        return seconds;
    }

    fn count_growth_seconds_for_leaf_limit(&mut self, limit: u128) -> u128 {
        let mut seconds = 0;
        let mut leaves = 1;
        loop {
            println!(
                "Seconds: {} and leaves: {}, branches: {}, elements: {}",
                seconds,
                leaves,
                self.branches.values().sum::<u128>(),
                self.elements
            );
            if leaves >= limit {
                break;
            }
            seconds += 1;
            let mut new_branch_count = HashMap::new();
            self.branches.iter().for_each(|(length, branch_count)| {
                if length + 1 >= self.growth {
                    let new_one_sized_branches = *branch_count;
                    let halved_branches = *branch_count * 2;
                    let elements_after_split = *branch_count * 2;
                    leaves += new_one_sized_branches;
                    if *length / 2 == 1 {
                        new_branch_count.insert(1, new_one_sized_branches + halved_branches);
                    } else {
                        new_branch_count.insert(1, new_one_sized_branches);
                        new_branch_count.insert(*length / 2, halved_branches);
                    }
                    self.elements += elements_after_split;
                } else {
                    new_branch_count.insert(length + 1, *branch_count);
                    self.elements += *branch_count;
                }
            });
            self.branches = new_branch_count;
        }

        return seconds;
    }
}
