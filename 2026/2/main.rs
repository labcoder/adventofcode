use std::path::Path;

const DISTANCES: [[u64; 6]; 6] = [
    //  r  o  y  g  b  v
    [   6, 1, 2, 3, 4, 5], // r
    [   5, 6, 1, 2, 3, 4], // o
    [   4, 5, 6, 1, 2, 3], // y
    [   3, 4, 5, 6, 1, 2], // g
    [   2, 3, 4, 5, 6, 1], // b
    [   1, 2, 3, 4, 5, 6], // v
];

fn color_pos(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color"),
    }
}

// part 2
fn distance_count(input: &str) -> u64 {
    let mut counts = [0_u64; 6];

    for c in input.trim().chars() {
        counts[color_pos(c)] += 1;
    }

    let mut current = color_pos('r');
    let mut total = 0;

    for color in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let next = color_pos(color);
        let count = counts[next];

        if count > 0 {
            total += DISTANCES[current][next] + 6 * (count - 1);
            current = next;
        }
    }

    total
}

fn main() -> std::io::Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input-1.txt");

    let input = std::fs::read_to_string(input_path)?;

    // part 1
    // let mut current = color_pos('r');
    // let mut total = 0;

    // for next_color in input.trim().chars() {
    //     let next = color_pos(next_color);
    //     total += DISTANCES[current][next];
    //     current = next;
    // }

    println!("{}", distance_count(&input));
    Ok(())
}
