use std::fs;

fn calculate_line(input: &str) -> i64 {
	for len in 1..(input.len() - 1) {
		let mut padded: Vec<char> = input.chars().collect();
		if padded.len() % len != 0 {
			let mut padding: Vec<char> = "?".repeat(padded.len() % len).chars().collect();
			padded.append(&mut padding);
		}
		let partitioned: Vec<Vec<char>> = (0..padded.len())
			.step_by(len)
			.map(|i| padded.iter().skip(i).take(len).map(|&c| c).collect())
			.collect();
		let mut pattern = partitioned[0].clone();
		for i in 1..partitioned.len() {
			pattern = pattern
				.iter()
				.zip(partitioned[i].iter())
				.map(|(&a, &b)| {
					if a == '?' || a == b {
						b
					} else if b == '?' {
						a
					} else {
						'#'
					}
				})
				.collect();
		}
		if !pattern.iter().any(|&c| c == '#') {
			return len as i64;
		}
	}

	input.len() as i64
}

fn solution(input: &str) -> i64 {
	input.lines().map(calculate_line).sum()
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

	const TEST_INPUT: &str = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

	#[test]
	fn test_solution() {
		let answer = solution(TEST_INPUT);
		assert_eq!(answer, 16);
	}

	#[test]
	#[ignore]
	fn test_solution2() {
		let answer = solution2(TEST_INPUT);
		assert_eq!(answer, 6);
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
