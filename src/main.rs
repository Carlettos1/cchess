use std::{error::Error, fs};

use cchess::{chess_controller::CChess, piece::PieceDefinition};

fn main() -> Result<(), Box<dyn Error>> {
    main_loop()
}

fn main_loop() -> Result<(), Box<dyn Error>> {
    let chess = CChess::default_display();
    draw(&chess);
    Ok(())
}

fn draw(chess: &CChess) {
    println!("{}", chess);
}
