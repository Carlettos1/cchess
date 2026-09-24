# CChess

**Current rules:** [settled gameplay decisions](engine/SETTLED_RULES.md) supersede earlier provisional timing, immunity, economy and board-shape notes below.

The replacement minimum-playable engine lives in [`engine/`](engine/README.md).
It has six classical pieces, promotion, a first set of abilities, four statuses,
validated turns and costs, king-removal victory, legal-target highlighting, and
deterministic action traces. All thirty-six RON-defined catalogue pieces include delayed effects,
egg hatching, Demonic death rewards, wall construction and penetrating siege rays.
Twenty card definitions add decks, summoning, utility plays and persistent effects;
logical clocks support delayed work, haste and cancellation.
Four-player free-for-all uses a 14×14 board, inward-facing armies and elimination.
It builds independently of the legacy compilation issues:

```sh
cargo run --manifest-path engine/Cargo.toml
cargo run --manifest-path engine/Cargo.toml -- --abilities-demo
cargo run --manifest-path engine/Cargo.toml -- --events-demo
cargo run --manifest-path engine/Cargo.toml -- --siege-demo
cargo run --manifest-path engine/Cargo.toml -- --cards-demo
cargo run --manifest-path engine/Cargo.toml -- --expansion-demo
cargo run --manifest-path engine/Cargo.toml -- --four-player
cargo test --manifest-path engine/Cargo.toml
```

See the [brief design comparison](engine/DESIGN_COMPARISON.md) for implementation,
original intent and gameplay expectations. See the [design gap report](engine/DESIGN_GAP.md) for remaining systems and
provisional rule decisions, and the [card/clock guide](engine/CARDS_AND_CLOCK.md)
for decks, timing and commands.

Play the full CChess army and terrain against AI:

```sh
cargo run --manifest-path engine/Cargo.toml -- --full-board --ai random
cargo run --manifest-path engine/Cargo.toml -- --full-board --four-player --ai first
```

The [new terminal interface](engine/TUI.md) opens automatically: use arrows and
Enter to play, A for abilities, C for cards, and ? for help. Use `--cli` to retain
the text command interface.

See the [full-board guide](engine/FULL_BOARD.md) for layouts, mixed seats and terrain.

Basic opponents are available with `--ai random` or `--ai first`. For mixed
four-player FFA seats, use `--four-player --players human,random,human,first`.
See the [AI guide](engine/AI.md) for policies, seeds, undo and the engine API.

For a silent Random-vs-Random game, use `--auto-play game.txt` (add
`--four-player` for four-way FFA, or `--full-board` for the full armies). Only the
final board is printed; the file records every action and resulting event.

The commands below describe the **legacy sandbox**, which has not been migrated.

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
