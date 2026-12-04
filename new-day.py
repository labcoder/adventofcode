import argparse
import fcntl
from pathlib import Path
import re


MAIN_RS = '''use std::path::Path;

fn main() -> std::io::Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input-1.txt");

    let _input = std::fs::read_to_string(input_path)?;
    Ok(())
}
'''


def create_file(path: Path, contents: str) -> None:
    try:
        with path.open("x", encoding="utf-8") as file:
            file.write(contents)
    except FileExistsError:
        if not path.is_file():
            raise


def main() -> None:
    parser = argparse.ArgumentParser(description="Set up a day of Advent of Code 2026.")
    parser.add_argument("day", type=int)
    day = parser.parse_args().day
    if day < 1:
        parser.error("day must be a positive integer")

    root = Path(__file__).resolve().parent
    day_dir = root / "2026" / str(day)
    target = f"2026-{day}"

    with (root / "Cargo.toml").open("r+", encoding="utf-8") as manifest:
        fcntl.flock(manifest, fcntl.LOCK_EX)
        contents = manifest.read()
        day_dir.mkdir(parents=True, exist_ok=True)
        create_file(day_dir / "main.rs", MAIN_RS)
        create_file(day_dir / "input-1.txt", "")

        if not re.search(rf'''^\s*name\s*=\s*["']{target}["']\s*(?:#.*)?$''', contents, re.MULTILINE):
            separator = "\n" if contents.endswith("\n") else "\n\n"
            manifest.write(f'{separator}[[bin]]\nname = "{target}"\npath = "2026/{day}/main.rs"\n')

    print(f"Day {day} is ready. Run it with: cargo run --bin {target}")


if __name__ == "__main__":
    main()
