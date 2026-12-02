use std::sync::LazyLock;
use std::collections::HashMap;

static INPUT: LazyLock<String> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2015-01.txt"))
		.expect("failed to load input.txt")
});

fn main() {
	let input = &*INPUT;
	
	let mut floor = 0;
	let mut count = 0;

	for char in input.chars() {
		match char {
			'(' => count += 1,
			')' => count -= 1,
			_ => (),
		}
		count += 1;
	}

	println!("{:?}", count);
}
