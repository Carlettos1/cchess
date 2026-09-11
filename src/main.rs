use cchess::{chess_controller::CChess, tui};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut chess = CChess::cchessboard();
    let mut plain = false;
    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--standard" => chess = CChess::default_chessboard(),
            "--custom" => chess = CChess::cchessboard(),
            "--gallery" => chess = CChess::default_display(),
            "--print" => plain = true,
            "--help" | "-h" => {
                println!("cchess [--standard|--custom|--gallery] [--print]\n\nInteractive terminal chess sandbox. Default: custom board.\nArrows/hjkl: navigate; Enter/Space: select or act; a: abilities;\nEsc: cancel; u: undo; p: pass; 1/2/3: switch board; q: quit.");
                return Ok(());
            }
            _ => return Err(format!("Unknown option: {argument}. Use --help.").into()),
        }
    }
    if plain {
        println!("{chess}");
    } else {
        tui::run(chess)?;
    }
    Ok(())
}
