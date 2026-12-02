use std::{
	fs,
	ops::{Add, Mul, Sub},
};

fn solution(input: &str) -> i64 {
	const TWO_CYCLES: &str = "roygbvroygbv";
	let mut sum = 0;
	let instructions: Vec<char> = input.trim().chars().collect();
	let mut at = 'r';
	for instruction in instructions {
		let standing_at = TWO_CYCLES.find(at).unwrap();
		sum += TWO_CYCLES[standing_at + 1..].find(instruction).unwrap() + 1;
		at = instruction;
	}
	sum as i64
}

fn solution2(input: &str) -> i64 {
	// Only works if input contains at least one of each char
	input.trim().len().sub(6).mul(6).add(31) as i64
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_solution() {
		let answer = solution("obbvb");
		assert_eq!(answer, 16);
	}

	#[test]
	fn test_solution2() {
		let answer = solution2("roygbvroygbvroygbv");
		assert_eq!(answer, 103);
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
