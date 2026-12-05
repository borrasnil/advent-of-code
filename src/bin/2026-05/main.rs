use std::collections::HashSet;
use std::sync::LazyLock;

static INPUT: LazyLock<Vec<String>> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-05.txt"))
		.expect("failed to load input.txt")
		.split_whitespace()
		.map(String::from)
		.collect()
});

#[derive(Debug, PartialEq)]
enum Operation {
	Normal(usize),
	Multiply(usize),
	Divide(usize),
	Replace(usize, usize),
	Octal,
	Backspace,
}

impl Operation {
	fn from_str(s: &str) -> Operation {
		if s.len() == 3 {
			return Operation::Normal(s[1..2].parse().expect("not a digit"));
		}

		match s {
			"[oct]" => Operation::Octal,
			"[bksp]" => Operation::Backspace,
			_ if &s[1..2] == "*" => Operation::Multiply(s[2..3].parse().expect("not a digit")),
			_ if &s[1..2] == "/" => Operation::Divide(s[2..3].parse().expect("not a digit")),
			_ => Operation::Replace(
				s[1..2].parse().expect("not a digit"),
				s[4..5].parse().expect("not a digit"),
			),
		}
	}

        fn apply(&self, v: usize) -> Option<usize> {
		let nv = match self {
			Operation::Normal(a) => v * 10 + a,
			Operation::Multiply(a) => v * a,
			Operation::Divide(a) => v / a,
			Operation::Replace(a, b) => v
				.to_string()
				.replace(&a.to_string(), &b.to_string())
				.parse()
				.expect("replace produced invalid number"),
			Operation::Octal => format!("{:o}", v).parse().expect("octal overflow"),
			Operation::Backspace => v / 10,
		};

                // Return none if the result passes 4 digits
		(nv <= 9999).then_some(nv)
	}
}

fn main() {
	let input = &*INPUT;
	let buttons: Vec<Operation> = input.iter().map(|b| Operation::from_str(b)).collect();

	let mut seen: HashSet<usize> = HashSet::from([0]);
	let mut frontier = vec![0usize];

	while !frontier.is_empty() {
		let mut next = Vec::new();
		for &v in &frontier {
			for op in &buttons {
				if let Some(nv) = op.apply(v) {
					if seen.insert(nv) {
						next.push(nv);
					}
				}
			}
		}
		frontier = next;
	}

	println!("{}", seen.iter().sum::<usize>());
}
