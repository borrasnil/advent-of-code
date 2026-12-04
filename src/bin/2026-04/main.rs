use std::sync::LazyLock;

static INPUT: LazyLock<Vec<String>> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-04.txt"))
		.expect("failed to load input.txt")
		.lines()
		.map(|l| l.trim().parse().expect("invalid values"))
		.collect()
});

#[derive(PartialEq, Debug)]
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

#[derive(PartialEq, Debug)]
struct Sequence {
        instructions: Vec<Instruction>,
}

impl Sequence {
        // Check if all instructions are the same
        fn is_single_color(&self) -> bool {
                let Some(first) = self.instructions.first() else { return true };
                self.instructions.iter().all(|x| x == first)
        }

        // Check if all instructions but one are wildcards
        fn has_single_instruction(&self) -> bool {
                self.instructions.iter()
                        .filter(|x| **x != Instruction::Wildcard)
                        .count() 
                        == 1
        }

        fn from_string(s: String) -> Self {
                Sequence { instructions: s.chars().map(|c| Instruction::from_char(c).unwrap()).collect() }
        }

        
	fn min_instructions(&self) -> usize {
		(1..=self.instructions.len())
			.find(|&p| self.period_feasible(p))
			.unwrap() // p == len always works
	}
}

fn main() {
	let input = &*INPUT;
        let instructions: usize = input.iter()
                .map(|line| {
                        let seq = Sequence::from_string(line.to_string());
                        if seq.is_single_color() || seq.has_single_instruction() { 
                                1
                        } else {
                                seq.min_instructions()
                        }
                })
                .sum();
        
	println!("{:?}", instructions);
}
