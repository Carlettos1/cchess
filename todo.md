# Remaining work

The 22 existing piece definitions now live in `assets/pieces/` and drive built-in
construction, action patterns, ability selection, and ability metadata. These are
remaining tasks, not completed features.

## Game actions and abilities

- [ ] Add ability selection, input collection, execution, and action reporting to
  `CChess::click` and `CChess::actions_at` (`src/chess_controller.rs`). The TUI now
  provides a separate ability picker and execution path; shared controller support
  is still needed.
- [ ] Enforce ability mana costs and cooldowns, deduct mana, and update the acting
  piece's cooldown, including abilities that move or replace it. Metadata is now
  loaded from RON, but the existing execution path does not enforce it.
- [ ] Validate actions at a central board entry point, including current-player
  ownership, destination legality, target protections, and ability input. Direct
  `Board::make` / `Piece::ability` calls currently assume valid input.
- [ ] Implement `Portal::use`, which currently panics (`src/ability.rs`).
- [ ] Audit ability edge cases: ram charges at board edges, promotion choices,
  revival without a matching dead piece, and shield bearer affecting enemies.
- [ ] Decide whether pawn double moves should require an unmoved pawn, and whether
  the king teleport should have radius five or total width five. Migration keeps
  the previous Rust rules; the old RON drafts described different behavior.

## Effects, types, and cards

- [ ] Implement demonic death mana rewards and toughness/health (`Type::on_be`).
- [ ] Wire action/target hooks into board execution; fix `Types::on_be` and
  `Effects::on_be`, which currently delegate to `on_do`.
- [ ] Make fire kill its victim when appropriate, and remove expired effects so
  ice/deactivation/invulnerability do not last indefinitely (`src/piece.rs`).
- [ ] Define stacking/upgrading rules for impenetrability, especially shield
  bearer buffs (`src/ability.rs`).
- [ ] Implement the `MoreMana` card's mana grant and settle whether it triggers
  each turn or round (`src/card.rs`).
- [ ] Finish the golem/necromancer content referenced by the source TODO, including
  piece definitions, behavior, and images.

## Further asset extensibility

- [ ] Allow arbitrary piece IDs to be instantiated without adding a `Piece` enum
  variant and registry entry. Existing variants remain for API/save compatibility.
- [ ] Add optional runtime catalog loading/reloading if asset edits must take
  effect without rebuilding; built-in assets are currently embedded and cached.
- [ ] Move special ability parameters into assets (catapult transport weight,
  effect ranges/durations, spawned pieces, and similar values). Special ability
  algorithms still use Rust handlers selected by RON effect names.
- [ ] Define and enforce the optional ability-level `pattern` field; existing
  assets use effect patterns or their specialized handler's validation instead.
- [ ] Expand ability execution regression tests beyond the existing rook test,
  including resource accounting, delayed events, and boundary positions.

## Terminal interface follow-up

- [ ] Enable ram and portal abilities after fixing their engine handlers; the TUI
  currently explains why they are unavailable.
- [ ] Update the old migration parity test for the intended bishop position-input
  ability and cannon range in the current RON assets.
- [ ] Add mouse interaction and persistent save/load if needed; the current TUI
  supports keyboard navigation and in-memory undo.
