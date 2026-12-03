use std::path::Path;

fn main() -> std::io::Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input-1.txt");

    let input = std::fs::read_to_string(input_path)?;

    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let height = grid.len();
    // let width = grid[0].len();

    // part 1 - simple squares with corners on the same line --------------------------------------
    // treat every '#' as a top left corner candidate
    // let mut count = 0;
    // for row in 0..height {
    //     for col in 0..width {
    //         if grid[row][col] != '#' {
    //             continue;
    //         }

    //         // max possible square dimensions from this coord
    //         let max_side = (height - 1 - row).min(width - 1 - col);
    //         for l in 1..=max_side {
    //             if grid[row][col + l] == '#'
    //                 && grid[row + l][col] == '#'
    //                 && grid[row + l][col + l] == '#' {
    //                 count += 1;
    //             }
    //         }
    //     }
    // }

    // part 2 - squares can be rotated ------------------------------------------------------------
    let mut trees = Vec::new();

    // collect all tree coordinates first in order
    for (row, cells) in grid.iter().enumerate() {
        for (col, &cell) in cells.iter().enumerate() {
            if cell == '#' {
                trees.push((row, col));
            }
        }
    }

    let mut count = 0;
    for (i, &(row, col)) in trees.iter().enumerate() {
        for &(row2, col2) in &trees[i + 1..] {
            let d_row = row2 - row;

            if d_row > col || row2 == height - 1 {
                break;
            }

            if col2 <= col {
                continue;
            }

            let d_col = col2 - col;
            let bottom_row = row2 + d_col;

            if bottom_row >= height {
                continue;
            }

            if grid[row + d_col][col - d_row] == '#' && grid[bottom_row][col2 - d_row] == '#' {
                count += 1;
            }
        }
    }

    println!("{}", count);
    Ok(())
}
