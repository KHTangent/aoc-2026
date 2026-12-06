use std::fs;

type Grid = Vec<Vec<bool>>;

fn parse_grid(input: &str) -> Grid {
	input
		.lines()
		.map(|l| l.chars().map(|c| c == '#').collect())
		.collect()
}

fn is_tree(grid: &Grid, col: i64, row: i64) -> bool {
	let rows = grid.len() as i64;
	let cols = grid[0].len() as i64;
	if col >= cols || col < 0 || row >= rows || row < 0 {
		return false;
	}
	grid[row as usize][col as usize]
}

fn solution(input: &str) -> i64 {
	let mut squares = 0;
	let forest = parse_grid(input);
	let h = forest.len() as i64;
	for row in 0..(h - 1) {
		for col in 0..(h - 1) {
			for next_tree_check in 1..(h - col) {
				if is_tree(&forest, row, col)
					&& is_tree(&forest, row, col + next_tree_check)
					&& is_tree(&forest, row + next_tree_check, col)
					&& is_tree(&forest, row + next_tree_check, col + next_tree_check)
				{
					squares += 1;
				}
			}
		}
	}
	squares
}

fn solution2(input: &str) -> i64 {
	let mut squares = 0;
	let forest = parse_grid(input);
	let h = forest.len() as i64;
	for row in 0..(h - 1) {
		for col in 0..(h - 1) {
			for next_tree_check in 1..(h - col) {
				for rotation in 0..next_tree_check {
					if is_tree(&forest, row, col)
						&& is_tree(&forest, row + rotation, col + next_tree_check - rotation)
						&& is_tree(&forest, row + next_tree_check - rotation, col - rotation)
						&& is_tree(
							&forest,
							row + next_tree_check,
							col + next_tree_check - 2 * rotation,
						) {
						squares += 1;
					}
				}
			}
		}
	}
	squares
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_solution() {
		let answer = solution(
			r".##..
.##.#
.....
#.##.
..##.
",
		);
		assert_eq!(answer, 2);
	}

	#[test]
	fn test_solution_crowded() {
		let answer = solution(
			r"#####
#####
#####
#####
#####
",
		);
		assert_eq!(answer, 30);
	}

	#[test]
	fn test_solution2() {
		let answer = solution2(
			r"#.###
.##.#
##.##
.#.#.
.##.#
",
		);
		assert_eq!(answer, 5);
	}

	#[test]
	fn test_solution2_crowded() {
		let answer = solution(
			r"#####
#####
#####
#####
#####
",
		);
		assert_eq!(answer, 196);
	}
}

fn get_entire_input_file() -> String {
	let filename = "input.txt";
	let contents = fs::read_to_string(filename).expect("Something went wrong reading the file");
	contents
}

fn main() {
	let file = get_entire_input_file();
	let answer = solution(&file);
	println!("Answer task 1: {}", answer);
	let answer = solution2(&file);
	println!("Answer task 2: {}", answer);
}
