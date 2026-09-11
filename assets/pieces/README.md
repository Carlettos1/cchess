# Piece definitions

All pieces are defined here. Constructors clone types and properties
from these definitions; movement, capture, attack, and ability selection use the
same definitions. Missing actions mean the piece cannot perform that action.
`mana_cost` and `cooldown` are also the source for `Ability::data()`.

Definitions are embedded with `include_str!` and parsed once, so library consumers
can run from any working directory. Rebuild after editing an asset. Register new
built-in pieces in `piece::definitions()` and the `Piece` enum/constructor mapping.
`cargo run` validates the RON files on disk; `cargo test` verifies the built-in
catalog and behavior. Unknown definition/action fields are rejected.

Types and properties use newtype notation (`types: ([Structure])`,
`mana_cost: (2)`). Cooldowns use `Round(n)`, `Turn(n)`, `Movement(n)`, or `None`.

Patterns describe reusable geometry. `PawnMove`, `SuperPawnMove`, `SuperPawnTake`,
and `RandomForward` retain the existing special movement rules. In particular,
pawns can currently double-step whenever the intermediate square is clear, and
the king's teleport uses a five-square radius, matching the Rust behavior before
migration. `DiagonalLeap` can jump intervening pieces; rays stop at occupied tiles.

Special effects such as `CatapultAbility` select Rust implementations in
`src/ability.rs`. Their internal algorithms and parameters remain in Rust.
The portal definition is present, but its ability is still unimplemented.
See the root `todo.md` for remaining game and extensibility work.
