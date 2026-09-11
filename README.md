# CChess

Run the interactive terminal sandbox:

```sh
cargo run
cargo run -- --standard
cargo run -- --gallery
```

The default is the custom CChess board. Use a terminal at least 48 columns by 16
rows; larger boards scroll with the cursor. Piece names and traits appear below
the board. White pieces are white and black pieces are magenta. Custom pieces
have distinct two-letter labels.

| Key | Action |
| --- | --- |
| Arrow keys or h/j/k/l | Move the cursor |
| Enter or Space | Select a piece, then perform a highlighted action |
| a | Open the selected piece's ability options |
| Left/Right or Tab, then Enter | Choose and execute an ability option |
| Esc | Cancel ability selection or clear the selected piece |
| u | Undo an action or board switch (up to 100 snapshots) |
| p | Pass one movement and advance the game clock |
| 1 / 2 / 3 | Standard board / custom board / piece gallery |
| q or Ctrl-C | Quit and restore the terminal |

Green squares / `.` indicate moves, red squares / `x` indicate captures, and `!`
indicates ranged attacks. The cursor is cyan with a `<` marker; a selected piece away from the cursor is marked `*`.
Ability options follow the piece's RON effect definition and are filtered by the
engine's availability checks. Promotion, directions, positional abilities,
paladin modes, and catapult launch parameters are selected in the ability picker.

This is a local sandbox for the existing rules: either side can act, and check,
checkmate, ability mana costs, and cooldowns are not enforced. Portal and ram
abilities are unavailable in the UI until their engine handlers are completed or
fixed. Undo restores the board, clock, and random state.

`cargo run -- --print --standard` prints the board without an interactive terminal.
`cargo run -- --help` lists command-line options.

The terminal layer uses [Crossterm](https://docs.rs/crossterm/0.29.0/crossterm/).
See [piece asset documentation](assets/pieces/README.md) and [remaining work](todo.md).

Run the interface tests with `cargo test tui::tests`. The older migration parity
test currently disagrees with the edited bishop/cannon assets and needs updating
to the intended game rules.
