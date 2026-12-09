use std::sync::LazyLock;
use std::collections::HashMap;

static INPUT: LazyLock<Passphrase> = LazyLock::new(|| {
	let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-01.txt")).expect("failed to load input.txt")

});

struct Passphrase {
        seed: String,
        start: usize,
        lenght: usize,
}

fn main() {
	let input = &*INPUT;


}
