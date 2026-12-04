use std::path::Path;

#[cfg(test)]
mod tests;

fn is_valid_cycle(barcode: &[u8], cycle: usize) -> bool {
    let mut spots: Vec<Option<u8>> = vec![None; cycle];

    for (i, &color) in barcode.iter().enumerate() {
        if color == b'?' {
            continue;
        }

        let spot: usize = i % cycle;

        match spots[spot] {
            None => spots[spot] = Some(color),
            Some(previous) if previous != color => return false,
            Some(_) => {}
        }
    }

    true
}

fn smallest_cycle(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();

    for cycle in 1..bytes.len() {
        if is_valid_cycle(bytes, cycle) {
            return cycle;
        }
    }

    bytes.len()
}

fn part_1(input: &str) -> usize {
    let total: usize = input.lines().map(smallest_cycle).sum();
    total
}

fn part_2(input: &str) -> usize {
    let barcode: String = input.lines().collect();
    let total: usize = smallest_cycle(&barcode);
    total
}

fn main() -> std::io::Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input-1.txt");

    let input = std::fs::read_to_string(input_path)?;

    let total = part_1(&input);
    let total_2 = part_2(&input);
    println!("{total}");
    println!("{total_2}");
    Ok(())
}
