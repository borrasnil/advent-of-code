use std::sync::LazyLock;
use std::collections::HashMap;

static INPUT: LazyLock<Vec<String>> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-09.txt"))
		.expect("failed to load input.txt")
		.lines()
                .map(|l| l.parse().expect("invalid input"))
		.collect()
});

fn main() {
	let input = &*INPUT;
	println!("{:?}", input);
}
