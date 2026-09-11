use crate::prelude::*;

impl CChess {
    pub fn cell_info(&self, pos: Pos) -> CellInfo<'_> {
        CellInfo {
            piece: self.board.get(&pos).and_then(|tile| match &tile.piece {
                Piece::None => None,
                piece => Some(piece),
            }),

            selected: self.selected == Some(pos.clone()),
            move_target: self.moves.contains(&pos),
            take_target: self.takes.contains(&pos),
            attack_target: self.attacks.contains(&pos),
            ability_target: self.abilities.contains(&pos),
        }
    }
}

pub struct CellInfo<'a> {
    pub piece: Option<&'a Piece>,
    pub selected: bool,
    pub move_target: bool,
    pub take_target: bool,
    pub attack_target: bool,
    pub ability_target: bool,
}

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Color as TerminalColor, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};

/// Interactive local sandbox for the existing game rules.
pub struct App {
    pub chess: CChess,
    pub cursor: Pos,
    pub status: String,
    history: Vec<CChess>,
    ability_options: Vec<(String, Info)>,
    ability_index: usize,
}

impl App {
    pub fn new(chess: CChess) -> Self {
        let cursor = chess
            .board
            .tiles
            .first()
            .map(|tile| tile.pos().clone())
            .unwrap_or_else(|| Pos::new(0, 0));
        Self {
            chess,
            cursor,
            status: "Select a piece with Enter. This is a local rules sandbox.".into(),
            history: Vec::new(),
            ability_options: Vec::new(),
            ability_index: 0,
        }
    }

    fn clear_selection(&mut self) {
        self.chess.selected = None;
        self.chess.moves.clear();
        self.chess.takes.clear();
        self.chess.attacks.clear();
        self.chess.abilities.clear();
        self.ability_options.clear();
        self.ability_index = 0;
    }

    fn remember(&mut self) {
        if self.history.len() == 100 {
            self.history.remove(0);
        }
        self.history.push(self.chess.clone());
    }

    fn travel(&mut self, dx: isize, dy: isize) {
        let mut next = self.cursor.shift(dx, dy);
        let max_x = self
            .chess
            .board
            .tiles
            .iter()
            .map(|t| t.pos().x)
            .max()
            .unwrap_or(0);
        while let Some(pos) = next {
            if pos.x > max_x || pos.y >= self.chess.height() {
                break;
            }
            if self.chess.board.contains(&pos) {
                self.cursor = pos;
                break;
            }
            next = pos.shift(dx, dy);
        }
    }

    fn activate(&mut self) {
        if !self.ability_options.is_empty() {
            let (_, info) = self.ability_options[self.ability_index].clone();
            let from = self.chess.selected.clone().unwrap();
            self.remember();
            self.chess.board.make(Action::ability(&from, info));
            self.chess.board.tick();
            self.clear_selection();
            self.status = "Ability used. Press u to undo.".into();
            return;
        }
        if let Some(from) = self.chess.selected.clone() {
            let valid = self.chess.has_move(&self.cursor)
                || self.chess.has_take(&self.cursor)
                || self.chess.has_attack(&self.cursor);
            if valid {
                self.remember();
                self.chess.click(self.cursor.clone());
                self.status = format!(
                    "Action: ({},{}) -> ({},{}). Press u to undo.",
                    from.x, from.y, self.cursor.x, self.cursor.y
                );
                return;
            }
            self.clear_selection();
        }
        if self.chess.board.has_piece(&self.cursor) {
            self.chess.click(self.cursor.clone());
            self.status = "Choose a highlighted target, or press a for abilities.".into();
        } else {
            self.status = "This square is empty.".into();
        }
    }

    fn abilities(&mut self) {
        let Some(from) = self.chess.selected.clone() else {
            self.status = "Select a piece first.".into();
            return;
        };
        let piece = self.chess.board.get_piece(&from).unwrap();
        let Some(definition) = piece.definition() else {
            return;
        };
        if definition.ability_action.is_none() {
            self.status = "This piece has no ability.".into();
            return;
        }
        // These handlers are unfinished or can run past board boundaries.
        if definition
            .ability_action
            .as_ref()
            .unwrap()
            .effects
            .iter()
            .any(|effect| {
                matches!(
                    effect,
                    ActionEffect::PortalAbility | ActionEffect::RamAbility
                )
            })
        {
            self.status = "This ability is not available: its engine handler needs completion or boundary fixes.".into();
            return;
        }
        let mut options = Vec::new();
        match definition.ability_action.as_ref().unwrap().effects.first() {
            Some(ActionEffect::Promotion) => {
                let data = piece.data().unwrap();
                for (name, constructor) in [
                    ("Queen", Piece::queen as fn(Color) -> Piece),
                    ("Rook", Piece::rook),
                    ("Bishop", Piece::bishop),
                    ("Knight", Piece::knight),
                ] {
                    options.push((
                        format!("Promote to {name}"),
                        Info::Piece(constructor(data.color.clone())),
                    ));
                }
            }
            Some(
                ActionEffect::BishopAbility
                | ActionEffect::RookAbility
                | ActionEffect::BuilderAbility,
            ) => {
                for direction in [Direction::N, Direction::E, Direction::S, Direction::W] {
                    options.push((
                        format!("Direction {direction:?}"),
                        Info::Direction(direction),
                    ));
                }
            }
            Some(
                ActionEffect::Move { .. }
                | ActionEffect::Teleport { .. }
                | ActionEffect::MoveActorToTarget
                | ActionEffect::RemoveTarget
                | ActionEffect::QueenAbility
                | ActionEffect::PaladinAbility,
            ) => {
                for tile in &self.chess.board.tiles {
                    let to = tile.pos().clone();
                    let label = format!("({}, {})", to.x, to.y);
                    if definition
                        .ability_action
                        .as_ref()
                        .unwrap()
                        .effects
                        .iter()
                        .any(|effect| matches!(effect, ActionEffect::PaladinAbility))
                    {
                        options.push((
                            format!("Attack {label}"),
                            Info::PaladinAbilityInfo(PaladinAbilityType::Attack(to.clone())),
                        ));
                        options.push((
                            format!("Protect {label}"),
                            Info::PaladinAbilityInfo(PaladinAbilityType::Invulnerability(
                                to.clone(),
                            )),
                        ));
                        if self
                            .chess
                            .board
                            .get_last_dead_with_color(piece.color().unwrap())
                            .is_some()
                        {
                            options.push((
                                format!("Revive {label}"),
                                Info::PaladinAbilityInfo(PaladinAbilityType::Revive(to)),
                            ));
                        }
                    } else {
                        options.push((format!("Move to {label}"), Info::Pos(to)));
                    }
                }
            }
            Some(ActionEffect::CatapultAbility) => {
                let distance = self
                    .chess
                    .board
                    .tiles
                    .iter()
                    .map(|t| t.pos().x.max(t.pos().y))
                    .max()
                    .unwrap_or(0)
                    + 1;
                for direction in [Direction::N, Direction::E, Direction::S, Direction::W] {
                    for neighbor in [
                        SubDirection::N,
                        SubDirection::NE,
                        SubDirection::E,
                        SubDirection::SE,
                        SubDirection::S,
                        SubDirection::SW,
                        SubDirection::W,
                        SubDirection::NW,
                    ] {
                        for length in 1..=distance {
                            options.push((
                                format!(
                                    "Launch {neighbor:?} neighbor {direction:?}, {length} squares"
                                ),
                                Info::Trio(
                                    Box::new(Info::Direction(direction.clone())),
                                    Box::new(Info::SubDirection(neighbor.clone())),
                                    Box::new(Info::Integer(length)),
                                ),
                            ));
                        }
                    }
                }
            }
            _ => options.push(("Use ability".into(), Info::Integer(0))),
        }
        options.retain(|(_, info)| {
            piece.can_do(&self.chess.board, Action::ability(&from, info.clone()))
        });
        self.ability_options = options;
        self.ability_index = 0;
        self.status = if self.ability_options.is_empty() {
            "No valid ability options in this position."
        } else {
            "Left/Right or Tab: choose ability option. Enter: use. Esc: cancel."
        }
        .into();
    }

    /// Returns false when the user requests exit.
    pub fn key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release {
            return true;
        }
        if key.code == KeyCode::Char('q')
            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            return false;
        }
        if !self.ability_options.is_empty() {
            match key.code {
                KeyCode::Right | KeyCode::Down | KeyCode::Tab => {
                    self.ability_index = (self.ability_index + 1) % self.ability_options.len()
                }
                KeyCode::Left | KeyCode::Up | KeyCode::BackTab => {
                    self.ability_index = (self.ability_index + self.ability_options.len() - 1)
                        % self.ability_options.len()
                }
                KeyCode::Enter => self.activate(),
                KeyCode::Esc => {
                    self.ability_options.clear();
                    self.status = "Ability cancelled.".into();
                }
                _ => (),
            }
            return true;
        }
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.travel(-1, 0),
            KeyCode::Right | KeyCode::Char('l') => self.travel(1, 0),
            KeyCode::Up | KeyCode::Char('k') => self.travel(0, 1),
            KeyCode::Down | KeyCode::Char('j') => self.travel(0, -1),
            KeyCode::Enter | KeyCode::Char(' ') => self.activate(),
            KeyCode::Esc => {
                self.clear_selection();
                self.status = "Selection cleared.".into();
            }
            KeyCode::Char('a') => self.abilities(),
            KeyCode::Char('u') => {
                if let Some(chess) = self.history.pop() {
                    self.chess = chess;
                    self.clear_selection();
                    self.status = "Undone.".into();
                } else {
                    self.status = "Nothing to undo.".into();
                }
            }
            KeyCode::Char('p') => {
                self.remember();
                self.chess.board.tick();
                self.clear_selection();
                self.status = "Passed one movement.".into();
            }
            KeyCode::Char('1') | KeyCode::Char('2') | KeyCode::Char('3') => {
                self.remember();
                self.chess = match key.code {
                    KeyCode::Char('1') => CChess::default_chessboard(),
                    KeyCode::Char('2') => CChess::cchessboard(),
                    _ => CChess::default_display(),
                };
                self.cursor = self.chess.board.tiles[0].pos().clone();
                self.clear_selection();
                self.status = "Board changed. Press u to restore the previous board.".into();
            }
            _ => (),
        }
        true
    }
}

fn symbol(piece: &Piece) -> &'static str {
    match piece {
        Piece::None => "  ",
        Piece::Pawn(_) => "P ",
        Piece::Knight(_) => "N ",
        Piece::Bishop(_) => "B ",
        Piece::Rook(_) => "R ",
        Piece::Queen(_) => "Q ",
        Piece::King(_) => "K ",
        Piece::Archer(_) => "Ar",
        Piece::Ballista(_) => "Ba",
        Piece::Builder(_) => "Bu",
        Piece::Cannon(_) => "Ca",
        Piece::Catapult(_) => "Ct",
        Piece::CrazyPawn(_) => "CP",
        Piece::Magician(_) => "Ma",
        Piece::Paladin(_) => "Pa",
        Piece::Ram(_) => "Ra",
        Piece::ShieldBearer(_) => "SB",
        Piece::Ship(_) => "Sh",
        Piece::SuperPawn(_) => "SP",
        Piece::TeslaTower(_) => "TT",
        Piece::Wall(_) => "Wa",
        Piece::Warlock(_) => "Wl",
        Piece::Portal(_) => "Po",
    }
}

fn line(out: &mut impl Write, row: u16, width: u16, text: &str) -> io::Result<()> {
    queue!(
        out,
        MoveTo(0, row),
        ResetColor,
        Print(
            text.chars()
                .take(width.saturating_sub(1) as usize)
                .collect::<String>()
        )
    )
}

pub fn draw(out: &mut impl Write, app: &App, width: u16, height: u16) -> io::Result<()> {
    queue!(out, ResetColor, Clear(ClearType::All))?;
    if width < 48 || height < 16 {
        line(
            out,
            0,
            width,
            "Resize terminal to at least 48 columns x 16 rows.",
        )?;
        return out.flush();
    }
    let board = &app.chess.board;
    let time = &board.time;
    line(
        out,
        0,
        width,
        &format!(
            "CCHESS | local sandbox | {:?} | round {} turn {} movement {}",
            board.current_player().color(),
            time.round,
            time.turn,
            time.movement
        ),
    )?;
    line(
        out,
        1,
        width,
        "Arrows/hjkl navigate | Enter select/act | a ability | Esc cancel",
    )?;
    line(
        out,
        2,
        width,
        "u undo | p pass | 1 standard | 2 custom | 3 gallery | q quit",
    )?;
    let cols = ((width - 5) / 5) as usize;
    let rows = (height - 10) as usize;
    let max_x = board.tiles.iter().map(|t| t.pos().x).max().unwrap_or(0);
    let max_y = board.tiles.iter().map(|t| t.pos().y).max().unwrap_or(0);
    let start_x = app
        .cursor
        .x
        .saturating_sub(cols / 2)
        .min((max_x + 1).saturating_sub(cols));
    let top_y = (app.cursor.y + rows / 2)
        .min(max_y)
        .max(rows.saturating_sub(1).min(max_y));
    for col in 0..cols {
        let x = start_x + col;
        if x > max_x {
            break;
        }
        queue!(
            out,
            MoveTo(5 + col as u16 * 5, 4),
            Print(format!(" {x:<4}"))
        )?;
    }
    for row in 0..rows {
        let Some(y) = top_y.checked_sub(row) else {
            break;
        };
        queue!(
            out,
            MoveTo(0, 5 + row as u16),
            ResetColor,
            Print(format!("{y:>3} "))
        )?;
        for col in 0..cols {
            let pos = Pos::new(start_x + col, y);
            let Some(tile) = board.get(&pos) else {
                continue;
            };
            let cell = app.chess.cell_info(pos.clone());
            let bg = if pos == app.cursor {
                TerminalColor::DarkCyan
            } else if cell.selected {
                TerminalColor::DarkYellow
            } else if cell.take_target || cell.attack_target {
                TerminalColor::DarkRed
            } else if cell.move_target {
                TerminalColor::DarkGreen
            } else if (pos.x + pos.y) % 2 == 0 {
                TerminalColor::AnsiValue(238)
            } else {
                TerminalColor::AnsiValue(234)
            };
            let fg = if tile.piece.color() == Some(&Color::Black) {
                TerminalColor::Magenta
            } else {
                TerminalColor::White
            };
            let marker = if cell.take_target {
                'x'
            } else if cell.attack_target {
                '!'
            } else if cell.move_target {
                '.'
            } else {
                ' '
            };
            queue!(
                out,
                MoveTo(5 + col as u16 * 5, 5 + row as u16),
                SetBackgroundColor(bg),
                SetForegroundColor(fg),
                Print(format!(
                    "{marker}{}{} ",
                    symbol(&tile.piece),
                    if pos == app.cursor {
                        '<'
                    } else if cell.selected {
                        '*'
                    } else {
                        ' '
                    }
                )),
                ResetColor
            )?;
        }
    }
    let details = match board.get_piece(&app.cursor).and_then(Piece::data) {
        Some(data) => format!(
            "({}, {}) {:?} {} | {:?} | effects {:?}",
            app.cursor.x, app.cursor.y, data.color, data.id, data.types, data.effects
        ),
        None => format!("({}, {}) Empty", app.cursor.x, app.cursor.y),
    };
    line(out, height - 5, width, &details)?;
    line(
        out,
        height - 4,
        width,
        "White pieces: white | Black: magenta | . move | x capture | ! attack | * selected",
    )?;
    if let Some((label, _)) = app.ability_options.get(app.ability_index) {
        line(
            out,
            height - 3,
            width,
            &format!(
                "Ability {}/{}: {}",
                app.ability_index + 1,
                app.ability_options.len(),
                label
            ),
        )?;
    } else {
        line(
            out,
            height - 3,
            width,
            "Sandbox: either side can act; engine does not enforce check, mana or cooldowns.",
        )?;
    }
    line(out, height - 2, width, &app.status)?;
    out.flush()
}

struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), ResetColor, Show, LeaveAlternateScreen);
    }
}

pub fn run(chess: CChess) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "The TUI requires an interactive terminal. Use --print for plain output.",
        ));
    }
    terminal::enable_raw_mode()?;
    let _guard = TerminalGuard;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, Hide)?;
    let mut app = App::new(chess);
    let mut last_size = None;
    let mut dirty = true;
    loop {
        let (width, height) = terminal::size()?;
        if dirty || last_size != Some((width, height)) {
            draw(&mut out, &app, width, height)?;
            last_size = Some((width, height));
            dirty = false;
        }
        if event::poll(std::time::Duration::from_millis(250))? {
            dirty = true;
            match event::read()? {
                Event::Key(key) if !app.key(key) => break,
                _ => (),
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, code: KeyCode) {
        assert!(app.key(KeyEvent::new(code, KeyModifiers::NONE)));
    }

    #[test]
    fn select_move_and_undo_restore_board_and_clock() {
        let mut app = App::new(CChess::default_chessboard());
        app.cursor = Pos::new(0, 1);
        let before = app.chess.board.clone();
        press(&mut app, KeyCode::Enter);
        assert!(app.chess.has_move(&Pos::new(0, 2)));
        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Enter);
        assert!(app.chess.board.is_empty(&Pos::new(0, 1)));
        assert!(app.chess.board.get(&Pos::new(0, 2)).unwrap().has_pawn());
        assert_ne!(app.chess.board.time, before.time);
        press(&mut app, KeyCode::Char('u'));
        assert_eq!(app.chess.board, before);
    }

    #[test]
    fn ability_picker_executes_and_can_be_undone() {
        let mut chess = CChess {
            board: Board::default(),
            ..Default::default()
        };
        chess
            .board
            .get_mut(&Pos::new(3, 3))
            .unwrap()
            .replace(Piece::queen(Color::White));
        let mut app = App::new(chess);
        app.cursor = Pos::new(3, 3);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('a'));
        assert_eq!(app.ability_options.len(), 8);
        let Info::Pos(target) = app.ability_options[0].1.clone() else {
            panic!("Expected position");
        };
        press(&mut app, KeyCode::Enter);
        assert!(app.chess.board.get(&target).unwrap().has_queen());
        assert!(app.chess.board.is_empty(&Pos::new(3, 3)));
        press(&mut app, KeyCode::Char('u'));
        assert!(app.chess.board.get(&Pos::new(3, 3)).unwrap().has_queen());
    }

    #[test]
    fn gallery_navigation_scrolls_and_tiny_terminals_render() {
        let mut app = App::new(CChess::default_display());
        app.cursor = Pos::new(0, 0);
        press(&mut app, KeyCode::Left);
        assert_eq!(app.cursor, Pos::new(0, 0));
        for _ in 0..21 {
            press(&mut app, KeyCode::Right);
        }
        assert_eq!(app.cursor, Pos::new(21, 0));
        let mut output = Vec::new();
        draw(&mut output, &app, 80, 24).unwrap();
        assert!(String::from_utf8(output).unwrap().contains("portal"));
        let mut output = Vec::new();
        draw(&mut output, &app, 40, 10).unwrap();
        assert!(String::from_utf8(output)
            .unwrap()
            .contains("Resize terminal"));
    }

    #[test]
    fn switching_boards_and_quitting() {
        let mut app = App::new(CChess::default_chessboard());
        press(&mut app, KeyCode::Char('3'));
        assert_eq!(app.chess.height(), 2);
        press(&mut app, KeyCode::Char('u'));
        assert_eq!(app.chess.height(), 8);
        assert!(!app.key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)));
    }
}
