use std::collections::HashSet;

fn make_append(app: i64) -> Box<dyn Fn(i64) -> i64> {
	Box::new(move |n| format!("{}{}", n, app).parse().unwrap())
}
fn make_multiply(mul: i64) -> Box<dyn Fn(i64) -> i64> {
	Box::new(move |n| n * mul)
}
fn make_divide(div: i64) -> Box<dyn Fn(i64) -> i64> {
	Box::new(move |n| n / div)
}
fn make_swap(from: i64, to: i64) -> Box<dyn Fn(i64) -> i64> {
	Box::new(move |n| {
		let from = from.to_string();
		let to = to.to_string();
		n.to_string().replace(&from, &to).parse().unwrap()
	})
}
fn oct(n: i64) -> i64 {
	format!("{n:o}").parse().unwrap()
}
fn bksp(n: i64) -> i64 {
	if n < 10 {
		return 0;
	}
	let str = n.to_string();
	str[0..str.len() - 1].parse().unwrap()
}

fn solution(input: &[impl Fn(i64) -> i64]) -> i64 {
	let mut possible: Vec<HashSet<i64>> = vec![HashSet::<i64>::from([0])];
	for round in 0..3 {
		let mut found = HashSet::<i64>::new();
		for operation in input {
			for &value in possible[round].iter() {
				found.insert(operation(value));
			}
		}
		possible.push(found);
	}
	possible
		.into_iter()
		.reduce(|acc, e| acc.union(&e).map(|&n| n).collect())
		.unwrap()
		.into_iter()
		.sum()
}

fn solution2(input: &[impl Fn(i64) -> i64]) -> i64 {
	let mut possible: Vec<HashSet<i64>> = vec![HashSet::<i64>::from([0])];
	let mut round = 0;
	let mut done = false;
	while !done {
		let mut found = HashSet::<i64>::new();
		for operation in input {
			for &value in possible[round].iter() {
				let calculated = operation(value);
				if calculated >= 10000 {
					found.insert(value);
				} else {
					found.insert(calculated);
				}
			}
		}
		done = possible.iter().any(|set| set == &found);
		possible.push(found);
		round += 1;
	}
	possible
		.into_iter()
		.reduce(|acc, e| acc.union(&e).map(|&n| n).collect())
		.unwrap()
		.into_iter()
		.sum()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_solution() {
		// [9] [*9] [/2] [1->9] [oct] [bksp]
		let answer = solution(&[
			make_append(9),
			make_multiply(9),
			make_divide(2),
			make_swap(1, 9),
			Box::new(oct),
			Box::new(bksp),
		]);
		assert_eq!(answer, 4268);
	}

	#[test]
	fn test_solution2() {
		let answer = solution2(&[
			make_append(9),
			make_multiply(9),
			make_divide(2),
			make_swap(1, 9),
			Box::new(oct),
			Box::new(bksp),
		]);
		assert_eq!(answer, 35332647);
	}
}

fn main() {
	// [0->4] [/2] [oct] [8] [*7] [1->9] [*6] [bksp] [9]
	let input = [
		make_swap(0, 4),
		make_divide(2),
		Box::new(oct),
		make_append(8),
		make_multiply(7),
		make_swap(1, 9),
		make_multiply(6),
		Box::new(bksp),
		make_append(9),
	];
	let answer = solution(&input);
	println!("Answer task 1: {}", answer);
	let answer = solution2(&input);
	println!("Answer task 2: {}", answer);
}
