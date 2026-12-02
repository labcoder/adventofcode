use std::path::Path;
use std::collections::HashMap;
// use std::cmp::Reverse; // unused in part 2

fn main() -> std::io::Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input-1.txt");

    let input = std::fs::read_to_string(input_path)?;
    let mut counts: HashMap<u64, usize> = HashMap::new();

    // set up map
    for line in input.lines() {
        let id = line.trim().parse::<u64>().expect("expected a number for ID");
        *counts.entry(id).or_insert(0) += 1;
    }

    dbg!(&counts);

    // sort and multiply
    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();

    // part 1 - top 3 most used IDs
    // ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), Reverse(id)));

    // part 2 - least 3 used IDs
    ranked.sort_unstable_by_key(|&(id, count)| (count, id));

    let ret: u64 = ranked.iter().take(3).map(|&(id, _)| id).product();
    println!("{ret}");
    Ok(())
}
