use std::sync::LazyLock;
use std::collections::HashMap;

static INPUT: LazyLock<Vec<i64>> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-01.txt"))
		.expect("failed to load input.txt")
		.lines()
		.map(|l| l.trim().parse().expect("invalid number"))
		.collect()
});

fn main() {
	let input = &*INPUT;
	let mut counts = HashMap::new();
	for n in input {
		*counts.entry(n).or_insert(0) += 1;
	}

	println!("{:?}", counts);
}
