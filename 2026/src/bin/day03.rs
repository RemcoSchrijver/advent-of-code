use aoc_2026::{Part, load_input, parse_part};

const DAY: &str = "day03";

fn main() {
    let part = parse_part().unwrap();
    match part {
        Part::Part1 => part1(load_input(DAY)),
        Part::Part2 => part2(load_input(DAY)),
    }
}

fn part1(input: Vec<String>) {
    let grid = parse_map(input);
    let answer = find_all_grid_aligned_squares(&grid);

    println!("The total number of squares in this grid are: {}", answer);
}

fn part2(input: Vec<String>) {
    let grid = parse_map(input);
    let answer = find_all_grid_aligned_squares(&grid) + find_all_non_grid_aligned_squares(&grid);
    // let answer = find_all_non_grid_aligned_squares(&grid);

    println!("The total number of squares in this grid are: {}", answer);
}

fn parse_map(input: Vec<String>) -> Vec<Vec<char>> {
    let mut result: Vec<Vec<char>> = Vec::new();
    for y in 0..input.len() {
        let row: Vec<char> = input[y].chars().collect();
        result.push(row);
    }
    return result;
}

const TREE_CHAR: char = '#';

fn find_grid_aligned_squares_for_position(grid: &Vec<Vec<char>>, (x, y): (usize, usize)) -> u128 {
    let mut square_count = 0;
    let row_slice: Vec<&char> = grid[y].iter().skip(x).collect();
    let mut potential_square_sizes: Vec<usize> = Vec::new();

    if row_slice.len() > 0 {
        for i in 1..row_slice.len() {
            if *row_slice[i] == TREE_CHAR {
                potential_square_sizes.push(i);
            }
        }
    }

    for size in potential_square_sizes {
        let left_bottom_char = grid.get(y + size).and_then(|row| row.get(x));
        let right_bottom_char = grid.get(y + size).and_then(|row| row.get(x + size));

        if left_bottom_char.is_some_and(|c| *c == TREE_CHAR)
            && right_bottom_char.is_some_and(|c| *c == TREE_CHAR)
        {
            square_count += 1;
        }
    }

    return square_count;
}

fn find_all_grid_aligned_squares(grid: &Vec<Vec<char>>) -> u128 {
    let mut result = 0;
    for y in 0..grid.len() {
        let row: &Vec<char> = &grid[y];
        for x in 0..row.len() {
            if row[x] == TREE_CHAR {
                result += find_grid_aligned_squares_for_position(&grid, (x, y));
            }
        }
    }

    return result;
}

fn find_non_grid_aligned_squares_for_position(
    grid: &Vec<Vec<char>>,
    (x, y): (usize, usize),
) -> u128 {
    let mut square_count = 0;
    let mut potential_square_rotations: Vec<(usize, usize)> = Vec::new();

    for y_j in (y + 1)..grid.len() {
        let row = grid.get(y_j);
        match row {
            Some(row) => {
                for x_j in (x + 1)..row.len() {
                    if row.get(x_j).is_some_and(|c| *c == TREE_CHAR) {
                        potential_square_rotations.push((x_j - x, y_j - y));
                    }
                }
            }
            None => continue,
        }
    }

    for (move_x, move_y) in potential_square_rotations {
        if x >= move_y {
            let (left_bottom_x, left_bottom_y) = (x - move_y, y + move_x);
            let left_bottom_char = grid
                .get(left_bottom_y)
                .and_then(|row| row.get(left_bottom_x));
            let right_bottom_char = grid
                .get(left_bottom_y + move_y)
                .and_then(|row| row.get(left_bottom_x + move_x));
            if left_bottom_char.is_some_and(|c| *c == TREE_CHAR)
                && right_bottom_char.is_some_and(|c| *c == TREE_CHAR)
            {
                square_count += 1;
            }
        }
    }

    return square_count;
}

fn find_all_non_grid_aligned_squares(grid: &Vec<Vec<char>>) -> u128 {
    let mut result = 0;
    for y in 0..grid.len() {
        let row: &Vec<char> = &grid[y];
        for x in 0..row.len() {
            if row[x] == TREE_CHAR {
                result += find_non_grid_aligned_squares_for_position(&grid, (x, y));
            }
        }
    }

    return result;
}
