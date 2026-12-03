use std::fs;

type Grid = Vec<Vec<bool>>;

fn solution(input: &str) -> i64 {
	let mut squares = 0;
	let forest: Grid = input
		.lines()
		.map(|l| l.chars().map(|c| c == '#').collect())
		.collect();
	let h = forest.len();
	for row in 0..(h - 1) {
		for col in 0..(h - 1) {
			for next_tree_check in 1..(h - col) {
				if next_tree_check + row >= h {
					break;
				}
				if forest[row][col]
					&& forest[row][col + next_tree_check]
					&& forest[row + next_tree_check][col]
					&& forest[row + next_tree_check][col + next_tree_check]
				{
					squares += 1;
				}
			}
		}
	}
	squares
}

fn solution2(input: &str) -> i64 {
	let mut sum = 0;
	for line in input.lines() {
		let num = line.parse::<i64>().unwrap_or(0);
		sum += num;
	}
	sum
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
		assert_eq!(answer, 6);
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
