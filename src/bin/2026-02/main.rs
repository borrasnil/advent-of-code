use std::sync::LazyLock;

static INPUT: LazyLock<String> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-02.txt"))
		.expect("failed to load input.txt")
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet
}

impl Waypoint {
	const COUNT: usize = 6;

	fn from_char(c: char) -> Option<Waypoint> {
	    match c {
		'r' => Some(Waypoint::Red),
		'o' => Some(Waypoint::Orange),
		'y' => Some(Waypoint::Yellow),
		'g' => Some(Waypoint::Green),
		'b' => Some(Waypoint::Blue),
		'v' => Some(Waypoint::Violet),
		_ => None,
	    }
	}	

	fn position(self) -> usize {
		self as usize
	}

	fn distance(self, other: Waypoint) -> usize {
	    match (other.position() + Waypoint::COUNT - self.position()) % Waypoint::COUNT {
		0 => Waypoint::COUNT, // "next" occurrence, so a full lap
		d => d,
	    }
	}
}

fn main() {
	let input = &*INPUT;

	let mut counts = [0usize; Waypoint::COUNT];
	for w in input.chars().filter_map(Waypoint::from_char) {
		counts[w.position()] += 1;
	}

	let rearranged: String = ['r', 'v', 'b', 'g', 'y', 'o']
		.iter()
		.flat_map(|&c| std::iter::repeat(c).take(counts[Waypoint::from_char(c).unwrap().position()]))
		.collect();

	let mut distance = 0;
	let mut way = Waypoint::Red;

	for c in rearranged.chars() {
		let new_way = Waypoint::from_char(c).unwrap();
		distance += way.distance(new_way);
		way = new_way;
	}

	println!("{:?}", distance);
}
