use std::sync::LazyLock;

static INPUT: LazyLock<Sequence> = LazyLock::new(|| {
	Sequence::from_string(
		std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-04.txt"))
			.expect("failed to load input.txt")
			.chars()
			.filter(|c| !c.is_whitespace())
			.collect::<String>(),
	)
});

#[derive(Debug)]
enum Instruction {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
	Wildcard,
}

impl Instruction {
	fn from_char(c: char) -> Option<Instruction> {
		match c {
			'r' => Some(Instruction::Red),
			'o' => Some(Instruction::Orange),
			'y' => Some(Instruction::Yellow),
			'g' => Some(Instruction::Green),
			'b' => Some(Instruction::Blue),
			'v' => Some(Instruction::Violet),
			'?' => Some(Instruction::Wildcard),
			_ => None,
		}
	}
}

impl PartialEq for Instruction {
	fn eq(&self, other: &Self) -> bool {
		if matches!(self, Instruction::Wildcard) || matches!(other, Instruction::Wildcard) {
			return true;
		}
		std::mem::discriminant(self) == std::mem::discriminant(other)
	}
}

#[derive(Debug)]
struct Sequence {
	instructions: Vec<Instruction>,
}

impl Sequence {
	fn from_string(s: String) -> Self {
		Sequence {
			instructions: s
				.chars()
				.map(|c| Instruction::from_char(c).expect("invalid char in barcode"))
				.collect(),
		}
	}

	fn min_instructions(&self) -> usize {
		let seq = &self.instructions;
		let n = seq.len();

		(1..=n)
			.find(|&k| {
				(0..k).all(|cell| {
					let mut known: Option<&Instruction> = None;
					(cell..n).step_by(k).all(|j| match &seq[j] {
						Instruction::Wildcard => true,
						c => match known {
							None => {
								known = Some(c);
								true
							}
							Some(first) => c == first,
						},
					})
				})
			})
			.expect("k = n is always valid: every position is its own cell")
	}
}

fn main() {
	println!("{}", INPUT.min_instructions());
}
