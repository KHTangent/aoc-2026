use std::{collections::HashMap, fs};

fn make_sorted_counts(input: &str) -> Vec<(i64, usize)> {
	let ints: Vec<i64> = input.lines().map(|l| l.parse().unwrap()).collect();
	let mut counts = HashMap::<i64, usize>::new();
	for i in ints.into_iter() {
		counts.entry(i).and_modify(|n| *n += 1).or_insert(1);
	}
	let mut a: Vec<(i64, usize)> = counts.into_iter().collect();
	a.sort_by_key(|a| a.1);
	a
}

fn solution(input: &str) -> i64 {
	make_sorted_counts(input)
		.iter()
		.rev()
		.take(3)
		.map(|v| v.0)
		.product()
}

fn solution2(input: &str) -> i64 {
	make_sorted_counts(input)
		.iter()
		.take(3)
		.map(|v| v.0)
		.product()
}

#[cfg(test)]
mod tests {
	use super::*;

	const TEST_INPUT: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

	#[test]
	fn test_solution() {
		let answer = solution(TEST_INPUT);
		assert_eq!(answer, 186276);
	}

	#[test]
	fn test_solution2() {
		let answer = solution2(TEST_INPUT);
		assert_eq!(answer, 193050);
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
