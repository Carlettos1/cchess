use std::fs;

use cchess::piece::PieceDefinition;

fn main() {
    fs::read_dir("./assets/pieces/")
        .unwrap()
        .flatten()
        .for_each(|file| {
            println!(
                "{file:?}\n{:?}\n------------",
                ron::from_str::<PieceDefinition>(&fs::read_to_string(file.path()).unwrap())
            );
        });
}
