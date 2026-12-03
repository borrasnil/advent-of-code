use std::sync::LazyLock;

static INPUT: LazyLock<Vec<String>> = LazyLock::new(|| {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/2026-03.txt"))
        .expect("failed to load input")
        .lines()
        .map(|l| l.trim().to_string())
        .collect()
});

fn line_hit_grid(start_index: usize, line: &str) -> Vec<usize> {
    line.chars()
        .skip(start_index)
        .enumerate()
        .filter(|(i, c)| *c == '#' && *i > 0) // i == 0 is the cell itself
        .map(|(i, _)| i)
        .collect()
}

fn line_hit_rotated(start_index: usize, line: String, input: &[String]) -> usize {
    // since we pass input we can do all the checks here
    todo!();
}

fn valid_grid_squares(start_index: usize, line_index: usize, targets: &[usize], input: &[String]) -> usize {
    let mut squares = 0;
    for &target in targets {
        if line_index + target >= input.len() { continue; }

        let bottom = input[line_index + target].as_bytes();
        if bottom[start_index] != b'#' || bottom[start_index + target] != b'#' { continue; }
        squares += 1;
    }
    squares
}

fn main() {
    let input = &*INPUT;
    let mut squares = 0;

    for (line_index, line) in input.iter().enumerate() {
        for (i, c) in line.chars().enumerate() {
            if c != '#' { continue; }

            let grid_hits = line_hit_grid(i, line);
            let rotated_hits = line_hit_rotated(i, line, input);
            squares += valid_grid_squares(i, line_index, &grid_hits, input);
            squares += rotated_hits;
        }
    }

    println!("{squares}");
}
