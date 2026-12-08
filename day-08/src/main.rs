fn solution(seed: &str, password_start: usize, password_length: usize) -> String {
	let mut hash = seed.to_string();
	let mut n = 1;
	while hash.len() < password_start + password_length {
		let to_add: String = hash.chars().skip(n - 1).take(n).collect();
		hash += to_add.chars().rev().collect::<String>().as_ref();
		n += 1;
	}
	hash[password_start - 1..password_start + password_length - 1].to_string()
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
		let answer = solution("abcde", 60, 8);
		assert_eq!(answer, "dceacbed");
	}

	#[test]
	#[ignore]
	fn test_solution2() {
		let answer = solution2("");
		assert_eq!(answer, 6);
	}
}

fn main() {
	let answer = solution("rdjqmwtp", 1672, 16);
	println!("Answer task 1: {}", answer);
	let answer = solution2("");
	println!("Answer task 2: {}", answer);
}
