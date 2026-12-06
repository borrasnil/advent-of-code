use std::sync::LazyLock;
use std::collections::HashSet;

static INPUT: LazyLock<Vec<String>> = LazyLock::new(|| {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-06.txt"))
		.expect("failed to load input.txt")
		.lines()
		.map(|l| l.trim().parse().expect("invalid number"))
		.collect()
});

#[derive(Debug)]
struct Light {
        id: usize,
        conns: Vec<usize>,
}

impl Light {
        fn from_seq(seq: &str) -> Light {
                let mut parts = seq.split(&['-', ',']);
                let id: usize = parts.next().unwrap().parse().expect("not a number");
                let conns: Vec<usize> = parts.map(|x| x.parse().expect("not a number")).collect();

                Light { id, conns }
        }
}




fn main() {
	let input = &*INPUT;
        let lights: Vec<Light> = input
                .iter()
                .map(|l| Light::from_seq(l))
                .collect();

        let ids: HashSet<usize> = lights
                .iter()
                .flat_map(|l| std::iter::once(l.id).chain(l.conns.iter().copied()))
                .collect();

        let size = (ids.len() as f64).sqrt() as usize;   
        let mut matrix: Vec<Vec<usize>> = vec![vec![0; size]; size];

        let mut row = 0;
        let mut column = 0;
        let mut seen: HashSet<usize> = HashSet::new();

        //Logic to fill the matrix here
        let start = lights.iter().filter(|l| l.conns.len() == 2).next().unwrap();
        matrix[row][column] = start.id;

        for i in 0..size-1 {
                let last = matrix[row][column];
                let next = lights
                        .iter()
                        .filter(|l| (l.conns.contains(&last) || l.id == last) && !seen.contains(&l.id))
                        .next()
                        .expect("no match found")
                        .id;

                column += 1;
                matrix[row][column] = next;
                seen.insert(next);
                dbg!(row, column);
        }

        let middle = matrix[size/2][size/2];
        println!("{:?}", middle);
        println!("{:?}", matrix);
}
