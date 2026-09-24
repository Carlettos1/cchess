Custom Chess Engine Design and Implementation Checklist

**Current rules:** [settled gameplay decisions](engine/SETTLED_RULES.md) supersede earlier provisional timing, immunity, economy and board-shape notes below.

A unified specification for directions patterns pieces abilities cards modifiers events and runtime resolution

**Purpose**  This document consolidates the current game design into one implementation reference. It records established mechanics, recommended architecture, unresolved choices, representative RON data, and checklists for building the engine in Rust.

**Core implementation decision**  Pieces and cards should share the same reusable mechanics. Patterns describe where an action can reach, target filters describe what may be selected, conditions describe whether an action is allowed, effects change state, modifiers change rules, and triggers react to events.

## Implementation status — playable and card milestones (2026-09-22)

The replacement core in [`engine/`](engine/README.md) implements the minimum
playable milestone independently of the legacy root crate. Its README records
the milestone's adopted rule decisions, scope, commands and verification.
Those decisions resolve the relevant open questions below for this milestone;
the unchecked broader checklists still describe the full target engine.

- [x] Dragon completes all 36 catalogue archetypes; Summon Dragon added to starter deck
- [x] Oni tag-seeking traversal; Necromancer revival records and explicit Undead suppression
- [x] Golem toughness/Heroic protection and Ogre directional shove with shared collisions
- [x] Basilisk gaze, Gargoyle rays and Mermaid targeted summon haste
- [x] Catapult compound transport selection and collision rules; Imp draw ability and Portal summon
- [x] Crazy Pawn seeded/serialized random rays and delayed sacrifice draw; Cannon and Ship
- [x] Warlock magic/buildable terrain targeting and Portal delayed summons with pending-work lock
- [x] Two/four-player square boards, inward orientations, elimination and live-seat turn order
- [x] Pawn, rook, bishop, knight, queen and king loaded from versioned RON
- [x] Move and Take through shared validation with legal-target highlighting
- [x] One action per turn and enforced acted state
- [x] Damage, removal and Tough one default
- [x] Deterministic action trace and geometry, rule, content and client tests

The core also supports Attack, action/mana costs, all four geometry orientations,
unique instance IDs and a semantic asset validator. Promotion, knight spawning,
bishop/queen movement abilities, one-use king teleport, Super Pawn cleansing,
Succubus deactivation, separate Magician Fire/Ice casts and all Paladin branches now
run through the shared rules. All thirty-six catalogue archetypes are available in the replacement,
including Mandragora, Tesla Tower, Spider, Spider Egg, Witch and Archer. Shared
queued effects, owner-turn scheduling, spawn/removal hooks, Demonic death mana,
source transformation and composite patterns support these additions. Shield Bearer,
Builder, Wall, Ballista and Ram now add persistent numeric stat changes, oriented
wall placement, penetrating traversal and collision/last-empty relocation.
`--siege-demo` and the terminal `preview` command expose these mechanics.
All four statuses have tested expiration, refresh, protection and cleanse rules.

The minimum card milestone is now implemented: 19 RON card definitions, unique
instances, Deck/Hand/Discard/OnBoard/Consumed zones, seeded shuffling, drawing and
PlayCard resolution. Summon Knight/Wall, Forced March, Second Wind, Fire/Ice,
Blood Pact and Royal Decree exercise shared targeting/effects, card triggers and
a controlled mana-cost modifier. Supply Cache, Event Haste and Cancel Event use
serialized work on movement, global turn, round or owner-turn clocks.
`--cards-demo` exposes these systems; see the [card/clock guide](engine/CARDS_AND_CLOCK.md)
for timing, deck choices, phase continuations and remaining limits.

King removal is the adopted victory rule. Promotion timing, status interactions,
cooldowns and resource defaults are provisional decisions documented in
[`engine/README.md`](engine/README.md). The original full-system requirements
below remain the target; see the [current gap report](engine/DESIGN_GAP.md) for
missing systems and semantic differences. General modifiers/augments, arbitrary
event matching and general continuations remain later work. Four-player free-for-all
is available with `--four-player`; its board and elimination policies are documented
in the engine README. Legacy compilation issues are intentionally untouched.

## How to use this document

- Treat statements marked Current design as intended gameplay unless a later decision replaces them.

- Treat statements marked Recommended model as the preferred engine architecture.

- Use each section checklist during implementation and mark decisions that have been tested.

- Keep RON definitions declarative. Add a custom Rust primitive only when generic mechanics cannot express a required rule cleanly.

## Document map

| **Part** | **Contents** |
| :-: | :-: |
| Foundations | Scope coordinates directions relative orientation and board limitations |
| Rules | Patterns targeting conditions actions effects events and resolution |
| Content | Piece data piece catalogue abilities cards modifiers and statuses |
| Runtime | Turn loop state model event queue determinism and serialization |
| Implementation | Rust modules RON examples tests milestones and open decisions |



# 1 Design goals and boundaries

The engine targets a square orthogonal lattice and supports ordinary two player orientation plus four player orientation. It should make custom pieces and cards data driven without forcing every mechanic into a separate Rust implementation. The system must remain deterministic enough for legal move highlighting, AI search, replays, undo, save and load, and eventual network validation.

## Supported scope

- Square boards with integer coordinates and eight neighboring subdirections

- Absolute and player relative movement definitions

- Different rules for move take attack and ability actions

- Piece archetypes loaded from RON and mutable piece instances stored in game state

- Summon utility and on board cards

- Persistent modifiers augments triggers scheduled events and status effects

- Two player and four player forward orientations

## Explicit non goals

- Hexagonal and triangular boards are not planned because their adjacency and movement semantics do not map cleanly to rook bishop and subdirection rules.

- Three player distorted square boards may be investigated later but are outside the initial geometry contract.

- The first version should not attempt an unrestricted programmable card rules language. Start with a controlled set of modifiers and effects.

### Implementation checklist

\[ \] Document the square lattice as an engine invariant.

\[ \] Choose board dimensions and whether multiple board shapes are needed in version one.

\[ \] Decide whether four player mode belongs in the first playable milestone.

\[ \] Define deterministic seeds for any random mechanic.

# 2 Coordinates directions and orientation

Positions use integer pairs. North increases y and east increases x. Absolute subdirections are written clockwise from north for readability. Relative directions are rotated into absolute vectors using the owning player orientation.

## Absolute directions

| **Direction** | **Vector** |
| :-: | :-: |
| N | 0  1 |
| E | 1  0 |
| S | 0  -1 |
| W | -1  0 |


## Absolute subdirections

| **Subdirection** | **Vector** |
| :-: | :-: |
| N | 0  1 |
| NE | 1  1 |
| E | 1  0 |
| SE | 1  -1 |
| S | 0  -1 |
| SW | -1  -1 |
| W | -1  0 |
| NW | -1  1 |


## Relative directions

| **Forward** | **F** | **B** | **L** | **R** | **FR** | **BR** | **BL** | **FL** |
| :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| N | N | S | W | E | NE | SE | SW | NW |
| E | E | W | N | S | SE | SW | NW | NE |
| S | S | N | E | W | SW | NW | NE | SE |
| W | W | E | S | N | NW | NE | SE | SW |


## Recommended representation

struct Pos \{ x: i32, y: i32 \}

 

enum Direction \{ N, E, S, W \}

enum SubDirection \{ N, NE, E, SE, S, SW, W, NW \}

enum RelDirection \{ F, B, L, R \}

enum RelSubDirection \{ F, FR, R, BR, B, BL, L, FL \}

 

fn to\_absolute(relative: RelSubDirection, forward: Direction) -\> SubDirection;

Use one rotation function instead of repeated lookup tables throughout the engine. Relative leaps can use the same rotation if they are introduced later.

### Implementation checklist

\[ \] Implement Pos arithmetic and bounds checking.

\[ \] Implement conversion between every relative and absolute direction.

\[ \] Add exhaustive rotation tests for all four forward orientations.

\[ \] Decide whether y increases upward in both engine state and rendering adapters.

# 3 Pattern system

A pattern describes geometry. It should generate or validate reachable positions without deciding whether the action is a move take attack or ability. Occupancy may stop traversal, but target eligibility belongs to target filters and action validation.

## Pattern catalogue

| **Pattern** | **Parameters** | **Meaning** |
| :-: | :-: | :-: |
| SelfOnly | None | Only the origin position |
| Ray | minimum maximum and subdirections | Positions along each ray; traversal stops at the board edge or a blocking piece |
| InfiniteRay | subdirections | Convenience syntax for an unbounded Ray |
| Step | subdirections | Convenience syntax for Ray with distance exactly one |
| FullStep | None | All eight adjacent positions |
| Leap | offset list | Origin plus each offset; intermediate occupancy is ignored |
| SymmetricalLeap | offset list | Expands sign changes and coordinate swaps for each supplied offset |
| DiagonalLeap | distance list | Expands each x into the four diagonal offsets plus or minus x |
| RelativeRay | range and relative subdirections | Rotates relative directions before ray traversal |
| RelativeInfiniteRay | relative subdirections | Relative unbounded ray convenience syntax |
| RelativeStep | relative subdirections | Relative one step convenience syntax |
| EndOfBoard | relative direction | Selects the final board position in the chosen relative direction |
| TaxicabRange | distance | Positions whose Manhattan distance is at most the limit |
| AreaSquare | distance | Positions whose Chebyshev distance is at most the limit |


## Normalization

Human friendly RON may retain InfiniteRay Step FullStep and similar aliases. During loading, normalize aliases to a smaller internal representation. Ray with a one to one range represents Step, and a Leap containing all adjacent offsets can represent FullStep. Keeping input syntax separate from normalized runtime data simplifies evaluation and testing.

## Random movement

RandomRay should not be a nondeterministic pattern evaluator. Represent it as a selection rule that chooses a direction through the controlled game RNG and then evaluates an ordinary Ray. Record the choice in the resolved action or event log so replays and network clients reproduce the same result.

## Preferred API

trait PatternEvaluator \{

    fn targets(&self, ctx: &PatternContext, origin: Pos) -\> Vec\<Pos\>;

\}

 

// A matches helper can be derived from targets when needed.

fn matches(pattern: &Pattern, ctx: &PatternContext, from: Pos, to: Pos) -\> bool;

### Implementation checklist

\[ \] Define the serializable input Pattern enum and normalized runtime pattern.

\[ \] Implement target generation for every deterministic pattern.

\[ \] Specify whether a blocking occupied square is included as the final ray target.

\[ \] Specify whether distance zero may target Self for abilities while remaining a non action for move take and attack.

\[ \] Add property based tests for symmetrical leap expansion and range boundaries.

\[ \] Move RandomRay selection into deterministic action resolution.

# 4 Target selection and conditions

Patterns answer where. A target specification also defines the origin and filters the generated positions. Conditions answer whether the source player and selected targets may perform the action at the current time.

## Target specification

struct TargetSpec \{

    origin: TargetOrigin,

    pattern: Pattern,

    filters: Vec\<TargetFilter\>,

    count: TargetCount,

\}

 

enum TargetOrigin \{

    Source,

    AnyFriendlyPiece,

    AnyEnemyPiece,

    Player,

    Board,

    Fixed(Pos),

\}

## Target filters

| **Group** | **Examples** |
| :-: | :-: |
| Occupancy | Empty Occupied Piece Tile |
| Ownership | Friendly Enemy Neutral |
| Identity | Archetype id card id ability id |
| Tags | Biological Structure Demonic Undead Heroic Immune |
| State | HasActed AbilityUnused Damaged Deactivated |
| Board | Buildable MagicTile Portal AdjacentToPortal |
| Comparison | Stat comparisons such as Transportable less than or equal to Strength |


## Conditions

- Ownership and current player checks

- Mana and action point requirements

- Cooldown ready and one use ability checks

- CardOnBoard requirements for abilities such as Magician fire and ice

- Tag status and stat comparisons

- Composite And Or and Not conditions

- Event context conditions such as EventPiece has tag Demonic

enum Condition \{

    ManaAtLeast(u32),

    ActionsAtLeast(u32),

    CooldownReady,

    AbilityUnused,

    CardOnBoard(CardId),

    HasTag(EntityRef, Tag),

    HasStatus(EntityRef, StatusKind),

    StatCompare(StatRef, CompareOp, StatRef),

    TargetExists(TargetSpec),

    And(Vec\<Condition\>),

    Or(Vec\<Condition\>),

    Not(Box\<Condition\>),

\}

### Implementation checklist

\[ \] Define TargetOrigin TargetFilter TargetCount and Condition.

\[ \] Make target resolution return stable ordering.

\[ \] Separate selectable targets from valid final action payloads.

\[ \] Create error variants that explain which condition failed.

\[ \] Add tests for card targets whose origin is any friendly piece.

# 5 Actions and validation

Move Take Attack and Ability remain distinct player intents. Their execution should produce lower level effects. This preserves semantic information for immunities triggers cards and logs while avoiding duplicate damage and movement code.

| **Action** | **Primary targets** | **Base requirement** | **Resolution intent** |
| :-: | :-: | :-: | :-: |
| Move | from and destination | Destination is empty | Move the source piece |
| Take | from and enemy destination | Enemy occupies destination | Deal take damage and move only if the target is removed |
| Attack | source may be implicit and enemy target | Enemy occupies target | Deal attack damage without moving |
| Ability | Source plus ability specific selections | Cost cooldown and conditions pass | Generate configured effects |
| PlayCard | Card plus optional targets | Card is in hand and costs and requirements pass | Resolve card effects or enter the on board zone |


## Common validation order

1.  Resolve the action source and confirm that it still exists.

2.  Confirm ownership current player and allowed turn phase.

3.  Collect active modifiers and build the effective action definition.

4.  Confirm remaining actions mana cooldown and one use state.

5.  Resolve the pattern and target filters.

6.  Confirm source restrictions and target receiving restrictions.

7.  Reserve or pay costs according to the chosen transaction policy.

8.  Generate effects and enqueue the initial action event.

## Action source

enum ActionSource \{

    Piece(EntityId),

    Card(CardInstanceId),

    Status(StatusInstanceId),

    Trigger(TriggerInstanceId),

    System,

\}

Every generated effect and event should retain its source. This supports rules such as card damage immunity, utility card discounts, or triggers that only react to piece abilities.

### Implementation checklist

\[ \] Define ActionIntent and ResolvedAction separately.

\[ \] Implement a validation result with structured failure reasons.

\[ \] Keep Move Take Attack Ability and PlayCard semantics in logs and events.

\[ \] Decide when costs are paid and whether failed resolution refunds them.

\[ \] Test that a Take moves the attacker only when the target is removed.

# 6 Effects and control flow

Effects mutate game state. Control flow combines effects without embedding whole piece algorithms in one growing ability enum. Specialized mechanics may still become custom primitives when their semantics cannot be expressed safely with the generic system.

## Core effects

| **Category** | **Candidate effects** |
| :-: | :-: |
| Pieces | MovePiece Damage RemovePiece Spawn Revive Transform |
| State | ModifyStat SetState ResetAction AddTag SuppressTag |
| Statuses | AddStatus RemoveStatus ReduceStatusDuration |
| Players | AddMana ModifyActions DrawCard DiscardCard |
| Cards | EnterBoardCard LeaveBoardCard ConsumeBoardCard |
| Timing | ScheduleEffects ModifyScheduledEvent |
| Rule linkage | EmitEvent ApplyModifier for temporary scoped changes |


## Control structures

- Sequence resolves effects in a defined order.

- Choice asks the player to select one branch and only then validates branch specific input.

- Conditional resolves one branch based on current or event context.

- ForEach applies an effect template to resolved targets in stable order.

- Traverse walks ordered positions and defines stop on pass on stop and on end behavior.

## Traversal primitive

Traverse \{

    pattern: InfiniteRay(\[N\]),

    stop\_when: StatCompare(Target.Impenetrable, Ge, Source.Strength),

    on\_pass: \[Damage(Target, 1)\],

    on\_stop: \[Damage(Target, 1), Damage(Source, 1)\],

    on\_end: \[Move(Source, LastEmpty)\],

\}

This structure can express Ballista and Ram behavior and can later support healing beams push effects teleport rays or terrain changes. The exact traversal event order must be fixed before content relies on it.

### Implementation checklist

\[ \] Define the minimal Effect enum required by the first playable pieces.

\[ \] Define explicit effect references such as Source SelectedTarget SpawnedPiece and LastEmpty.

\[ \] Implement Choice with branch specific input rather than forcing every branch to share one AbilityInfo type.

\[ \] Implement Traverse only after ordering and blocker semantics are tested.

\[ \] Add a controlled Custom effect escape hatch and track every use.

# 7 Piece archetypes and instances

RON should store immutable archetype definitions. A running match stores instances that reference an archetype and contain owner position mutable state current stats and statuses. This prevents shared definition data from becoming accidental match state.

struct PieceArchetype \{

    id: PieceArchetypeId,

    display\_name: String,

    action\_rules: Vec\<ActionRule\>,

    abilities: Vec\<AbilityDef\>,

    tags: Vec\<Tag\>,

    base\_stats: Stats,

    triggers: Vec\<TriggerDef\>,

\}

 

struct PieceInstance \{

    id: EntityId,

    archetype: PieceArchetypeId,

    owner: PlayerId,

    position: Pos,

    stats: Stats,

    state: PieceState,

    statuses: Vec\<StatusInstance\>,

\}

## Action rule

struct ActionRule \{

    kind: ActionKind,

    target: TargetSpec,

    conditions: Vec\<Condition\>,

    costs: ActionCost,

    effects: Vec\<Effect\>,

\}

For a pawn, movement and taking become two action rules with different patterns and occupancy filters. The Pattern type itself does not know that one rule moves and the other captures.

### Implementation checklist

\[ \] Define stable string identifiers for archetypes abilities cards statuses and modifiers.

\[ \] Create validated registries that reject duplicate or missing identifiers.

\[ \] Ensure instances contain no cloned action definitions unless modifiers require an effective view.

\[ \] Define death pile records needed for revival and linked piece mechanics.

# 8 Tags stats state and statuses

The original Type and Property split mixes identity labels numeric characteristics and mutable values. A clearer model separates Tags Stats State and Statuses. RON can retain familiar names while the loader migrates them into the correct category.

| **Category** | **Meaning** | **Examples** |
| :-: | :-: | :-: |
| Tags | Boolean identity or classification | Biological Structure Demonic Undead Immune Heroic |
| Stats | Numeric characteristics used by rules | Transportable Impenetrable Strength Tough |
| State | Mutable per instance values | Damage or Taken AbilityUsed ActedThisTurn cooldowns links |
| Statuses | Temporary effects with duration | Deactivate Fire Ice Invulnerable |


## Tag and stat semantics

| **Name** | **Category** | **Current meaning** |
| :-: | :-: | :-: |
| Biological | Tag | Classifies a living biological piece |
| Structure | Tag | Classifies a constructed piece |
| Demonic | Tag | May provide mana when the piece dies through a trigger |
| Undead | Tag | Revived state that suppresses specified tags rather than silently deleting them |
| Immune | Tag | Abilities do not affect the piece under the current rule |
| Heroic | Tag | Attacks do not affect the piece under the current rule |
| Transportable | Stat | Maximum strength requirement for forced transport |
| Impenetrable | Stat | Defense used by penetrating traversal |
| Strength | Stat | Power used by transport and penetrating traversal |
| Tough | Stat | Damage capacity before removal |
| Damage | State | Accumulated damage formerly represented as Taken |
| AbilityUsed | State | Whether a one use ability was consumed |
| Links | State | Entity relationships such as necromancer revival records |


## Status semantics

| **Status** | **Current effect** | **Decision required** |
| :-: | :-: | :-: |
| Deactivate duration | Cannot perform actions | Clarify whether passive triggers remain active |
| Ice duration | Cannot perform actions | Differentiate it from Deactivate or merge them |
| Fire duration | Takes one damage when duration expires | Define stacking and whether removal cancels the damage |
| Invulnerable duration | Cannot receive actions | Clarify whether global and self effects can still affect it |


## Undead suppression

Do not implement Undead as a hidden instruction to ignore every other tag. Define explicit suppression such as Suppress Biological Heroic and Immune. Query effective tags through one function so cards and abilities see the same result.

## Impenetrable and strength

A penetrating traversal stops when defender Impenetrable is greater than or equal to source Strength. Pieces before the blocker receive the configured pass effect. Ballista does not damage the blocking piece or itself. Ram damages the blocker and itself when stopped. Immune pieces ignore ability damage but do not stop the traversal unless their Impenetrable value is sufficient.

## Tough and damage

A piece with Tough n starts with Damage zero and is removed when damage reaches its defined threshold. Decide whether ordinary pieces implicitly have Tough one or use a separate default health rule. Use Damage as the state name because Take is an action kind rather than a health unit.

### Implementation checklist

\[ \] Finalize the effective tag query and Undead suppression list.

\[ \] Choose health threshold semantics for Tough and ordinary pieces.

\[ \] Define status stacking refreshing and expiration timing.

\[ \] Differentiate or merge Ice and Deactivate.

\[ \] Write interaction tests for Immune Heroic Invulnerable Take Attack and Ability.

\[ \] Write Ballista and Ram blocker tests for lower equal and higher defense values.

# 9 Piece catalogue

The following tables preserve the current piece concepts. Pattern aliases may be normalized internally. A dash means that the piece does not provide that action in the current design.

## Classical pieces

| **Id** | **Move** | **Take** | **Attack** | **Ability** | **Tags and stats** |
| :-: | :-: | :-: | :-: | :-: | :-: |
| pawn | RelativeRay 1 to 2 F | RelativeStep FL FR | - | Promotion | Biological Transportable 1 |
| knight | SymmetricalLeap 1 2 | Same as move | - | Spawn two pawns | Biological Transportable 3 |
| bishop | InfiniteRay diagonals | Same as move | - | Orthogonal one step move | Biological Transportable 2 |
| rook | InfiniteRay orthogonal | Same as move | - | Throw all rooks in a centered 5×5 square | Structure |
| queen | InfiniteRay all | Same as move | - | Knight move | Biological Heroic |
| king | FullStep | Same as move | - | One use AreaSquare 5 move | Biological Heroic Immune |


## Starting pieces

| **Id** | **Move** | **Take** | **Attack** | **Ability** | **Tags and stats** |
| :-: | :-: | :-: | :-: | :-: | :-: |
| super\_pawn | Forward 2 plus diagonals | Forward 1 plus diagonals | - | Cleanse nearby piece | Biological Immune Transportable 2 |
| crazy\_pawn | Random chosen Ray 2 | Same as move | - | Self removal then draw two | Biological Transportable 1 |
| shield\_bearer | RelativeRay 2 F | RelativeStep FL FR | - | Increase Impenetrable | Biological Transportable 1 |
| builder | DiagonalLeap 2 | Diagonal Step | - | Build three walls | Biological Transportable 3 |
| wall | - | - | - | - | Structure Impenetrable 3 |
| cannon | Orthogonal Step | - | AreaSquare 5 | - | Structure |
| catapult | Orthogonal Step | - | - | Transport nearby piece | Structure Strength 3 |
| ship | Ray 3 all | FullStep | - | Damage six side directions | Structure |
| tesla\_tower | Orthogonal Step | Same as move | - | Delayed structure deactivation | Structure |
| archer | Taxicab 2 | - | Taxicab 6 | - | Biological Transportable 3 |
| ballista | Orthogonal Step | - | - | Penetrating ray | Structure Strength 2 |
| ram | Orthogonal Step | - | - | Moving penetrating ray | Structure Strength 4 |
| warlock | Diagonal Ray 2 | - | - | Create portals | Demonic Immune Transportable 5 |
| paladin | InfiniteRay all | Same as move | - | Card based choice | Biological Heroic Immune Transportable 4 |
| magician | Orthogonal Ray 2 | - | - | Apply unlocked fire and ice | Biological Heroic Immune Transportable 4 |


## Demonic pieces

| **Id** | **Move** | **Take** | **Attack** | **Ability** | **Tags and stats** |
| :-: | :-: | :-: | :-: | :-: | :-: |
| basilisk | InfiniteRay diagonals | Same as move | - | Deactivate first distant targets | Demonic |
| dragon | Knight leap plus FullStep | Same as move | - | - | Immune Heroic Tough 3 |
| gargoyle | Orthogonal Ray 5 | Same as move | - | - | Demonic |
| golem | Taxicab 2 | Same as move | - | - | Demonic Heroic Tough 3 |
| imp | Knight leap | - | - | Draw a card | Demonic Transportable 1 |
| mandragora | FullStep | - | - | Scheduled mana | Demonic Transportable 1 |
| mermaid | Knight leap plus FullStep | Same as move | - | Reduce nearby summon delay | Demonic Biological Transportable 3 |
| necromancer | Orthogonal Ray 2 | - | - | Revive as Undead | Demonic |
| ogre | Taxicab 2 | Same as move | - | Throw adjacent piece | Demonic Tough 2 |
| oni | Orthogonal Ray 5 plus leap | Same as move | - | Seek Heroic piece by ray | Demonic Biological |
| portal | - | - | - | Delayed summon | Demonic |
| spider | Knight leap | Same as move | - | Create egg | Demonic Biological Transportable 3 |
| spider\_egg | - | - | - | Timed hatch | Demonic Biological Transportable 1 |
| succubus | InfiniteRay diagonals | Same as move | - | Deactivate nearby Biological | Demonic Transportable 2 |
| witch | Orthogonal Ray 5 plus FullStep | Same as move | - | Damage adjacent pieces | Demonic |


## Catalogue consistency notes

- The original Super Pawn entry used FRelativeRay which should be replaced by a defined RelativeRay rule or a named composite action rule.

- Dragon and Golem are listed among demonic units but their source tags omit Demonic. Confirm whether this is intentional.

- Warlock is a starting piece with the Demonic tag. Confirm whether its death grants mana under the same rule as portal summoned units.

- Pawn movement currently allows two forward squares on every move. This intentionally differs from classical chess and must not acquire a first move only condition unless the design changes.

### Implementation checklist

\[ \] Create one RON archetype file for each catalogue row.

\[ \] Resolve every catalogue consistency note.

\[ \] Add loader validation that every declared ability identifier exists.

\[ \] Generate a content report that lists effective actions tags and stats for every archetype.

# 10 Piece abilities

An ability definition should combine costs requirements target specifications control flow and effects. The table records every current ability and a likely decomposition into generic primitives.

| **Piece** | **Recommended decomposition** |
| :-: | :-: |
| pawn | Choose promotion archetype then Transform or Spawn at Self and remove the pawn |
| knight | Resolve left and right adjacent positions and Spawn pawn where valid |
| bishop | Choose one empty orthogonal Step target then MovePiece |
| rook | Freeze all rooks in AreaSquare(2), including self and either owner; advance front to back in a chosen orthogonal direction, trying capture then falling back to movement |
| queen | Choose a SymmetricalLeap 1 2 empty target then MovePiece |
| king | AbilityUnused plus AreaSquare 5 target then MovePiece and set AbilityUsed |
| super\_pawn | Taxicab or AreaSquare 2 friendly target then RemoveStatus all removable statuses |
| crazy\_pawn | RemovePiece Source then ScheduleEffects next turn DrawCard 2 |
| shield\_bearer | ForEach selected nearby pieces ModifyStat Impenetrable plus 1 including zero to one |
| builder | Choose forward orientation then Spawn wall at relative F FL FR if placement rules pass |
| catapult | Select adjacent transportable target choose direction and range then forced movement with collisions |
| ship | Resolve six adjacent directions excluding relative F and B then Damage 1 |
| tesla\_tower | Schedule after two turns then add Deactivate 6 to every enemy Structure |
| ballista | Traverse chosen direction stop on Impenetrable greater or equal Strength damage pass targets only |
| ram | Traverse chosen direction damage pass targets move through spaces and damage blocker and self when stopped |
| warlock | Resolve FullStep empty buildable magic tiles then Spawn portal on each valid target |
| paladin | Choice of damage Demonic anywhere add Invulnerable 5 or revive latest friendly death; require and consume matching on board card |
| magician | Apply Fire and Ice to enemies when the corresponding on board cards unlock those branches |
| basilisk | For each orthogonal Ray distance 3 to 10 add Deactivate 3 to the first enemy hit |
| imp | DrawCard 1 with low cooldown and no mana cost |
| mandragora | Schedule AddMana 1 next turn and AddMana 2 on the following turn |
| mermaid | If adjacent to portal select a friendly scheduled summon and reduce remaining delay by two |
| necromancer | Select empty TaxicabRange 3 target revive latest friendly death then add Undead and suppress specified tags |
| ogre | Select FullStep piece and push three squares in the same direction; collision damages both and stops |
| oni | Traverse selected direction seeking Heroic; place beside it when possible or at the last empty square |
| portal | Select summon archetype and adjacent direction then schedule Spawn with archetype dependent delay; lock until completion |
| spider | Spawn spider egg at relative F then schedule its hatch |
| succubus | Select Biological unit in TaxicabRange 3 then add Deactivate |
| witch | ForEach FullStep occupied target Damage 1 |


## Ability design rules

- Ability input is derived from target and choice declarations. Avoid one global AbilityInfo enum if branches require unrelated payloads.

- Costs cooldowns and one use state are conditions and costs, not effect implementation details.

- Scheduled behavior stores effects plus source and context rather than a closure or raw Rust function.

- Complex forced movement and collision need explicit tested semantics before being reused by Catapult Ogre Rook and Ram.

### Implementation checklist

\[ \] Implement simple abilities first using Spawn MovePiece Damage DrawCard and AddStatus.

\[ \] Implement scheduled effects before Tesla Tower Mandragora Portal and Spider Egg.

\[ \] Implement forced movement before Catapult Ogre Rook and Ram.

\[ \] Implement revival records before Paladin and Necromancer.

\[ \] Record custom primitives still required after generic decomposition.

# 11 Cards and card zones

Cards share conditions targets effects modifiers and triggers with pieces. Their kind mainly determines their lifetime after play.

| **Card kind** | **Resolution** | **Typical use** |
| :-: | :-: | :-: |
| Summon | Resolve placement and Spawn then discard | Create a piece next to a friendly piece |
| Utility | Resolve immediate effects then discard | Extra actions mana draw status changes or event changes |
| OnBoard | Enter a persistent card zone | Unlock abilities supply modifiers or react through triggers until removed |


## Suggested zones

- Deck for undrawn personal cards

- Hand for playable card instances

- Discard for resolved summon and utility cards

- OnBoard for persistent active cards

- Optional Exile or Consumed zone for cards that must not return

## Summon placement rule

A summon card selects an empty FullStep position whose origin is any friendly piece. If the same square is adjacent to several pieces it remains one target. The Spawn effect references the selected square.

(

    id: "summon\_ogre",

    kind: Summon,

    cost: (mana: 4, actions: 1),

    target: (

        origin: AnyFriendlyPiece,

        pattern: FullStep,

        filters: \[Empty\],

        count: Exactly(1),

    ),

    effects: \[Spawn(archetype: "ogre", at: SelectedTarget)\],

)

## Utility examples

| **Card** | **Text concept** | **Engine representation** |
| :-: | :-: | :-: |
| Forced March | Gain two additional actions this turn | ModifyActions owner plus 2 with UntilEndOfTurn duration |
| Second Wind | A friendly piece that acted may act again | Target Friendly and HasActed then ResetAction |
| Event Haste | Reduce one friendly scheduled event by two turns | Select scheduled event then ModifyScheduledEvent minus 2 |


## On board examples

| **Card** | **Persistent rule** | **Representation** |
| :-: | :-: | :-: |
| Fire | Unlock Magician fire ability | Magician condition CardOnBoard Fire |
| Ice | Unlock Magician ice ability | Magician condition CardOnBoard Ice |
| Royal Decree | Heroic abilities cost one less mana | Modifier selector Ability plus SourceHasTag Heroic then AddManaCost minus 1 |
| Blood Pact | Gain one mana when a Demonic piece dies | Trigger PieceDied plus EventPiece Demonic then AddMana owner 1 |


## Card definition

struct CardDef \{

    id: CardId,

    kind: CardKind,

    costs: ActionCost,

    requirements: Vec\<Condition\>,

    target: Option\<TargetSpec\>,

    effects: Vec\<Effect\>,

    modifiers: Vec\<ModifierDef\>,

    triggers: Vec\<TriggerDef\>,

\}

### Implementation checklist

\[ \] Define card instances separately from card definitions.

\[ \] Implement deck hand discard and on board zones.

\[ \] Implement summon targeting from any friendly piece with duplicate square removal.

\[ \] Decide which card kinds consume normal actions by default.

\[ \] Define how on board cards are removed consumed or destroyed.

\[ \] Test ability unlocks by querying card state rather than mutating piece definitions.

# 12 Modifiers and augments

An effect changes stored game state. A modifier changes how a rule is interpreted while its source is active. An augment is a modifier aimed at another card or class of cards before that card resolves.

| **Concept** | **Example** | **Category** |
| :-: | :-: | :-: |
| Gain two mana | Player mana changes immediately | Effect |
| Abilities cost one less mana | Effective cost changes while source remains active | Modifier |
| Summoned pieces gain Tough plus one | A summon card receives an added post spawn effect | Augment |
| Summon at range two | A summon card target pattern is expanded | Augment |


## Modifier pipeline

1.  Load the base action card or ability definition.

2.  Collect active modifiers whose selectors match the source kind owner tags card kind and other declared fields.

3.  Sort modifiers by deterministic layer priority and source identifier.

4.  Apply controlled operations to produce an effective definition.

5.  Validate costs conditions and targets using the effective definition.

6.  Resolve effects while preserving base and applied modifier identifiers in the log.

## Initial controlled operations

- AddManaCost with a floor at zero

- AddActionCost with a floor at zero

- AddDamage

- AddRange for supported range patterns

- AddEffect at a defined phase such as AfterSpawn

- AddActionsPerTurn

- UnlockAbility only if condition based unlocking is insufficient

## Augment examples

| **Augment** | **Selector** | **Operation** |
| :-: | :-: | :-: |
| Reinforced Summoning | CardKind Summon | After Spawn add ModifyStat SpawnedPiece Tough plus 1 |
| Extended Summoning | CardKind Summon | Increase supported summon pattern range |
| Efficient Summoning | CardKind Summon | AddManaCost minus 1 |
| Demonic Ritual | CardKind Summon | After Spawn damage SpawnedPiece 1 and DrawCard 2 |
| Mass Mobilization | Card id Forced March | Increase ModifyActions amount from 2 to 3 |


Avoid arbitrary replacement insertion and removal of any nested rule in the first version. Each permitted operation should have explicit combination and conflict semantics.

### Implementation checklist

\[ \] Define ModifierSelector and a small ModifierOperation enum.

\[ \] Define modifier priority layers and stable tie breaking.

\[ \] Define stacking rules for repeated cost range and damage modifiers.

\[ \] Track the source and lifetime of every active modifier.

\[ \] Add snapshot tests that show the base and effective card definitions.

\[ \] Expand the modifier language only when a real card requires it.

# 13 Events triggers and scheduled work

An event records something that happened or is about to resolve. A trigger matches an event and produces effects. An event queue resolves generated work in deterministic order and prevents one global hardcoded event sequence from becoming the only way to add mechanics.

## Action and state events

| **Event family** | **Examples** |
| :-: | :-: |
| Actions | ActionStarted MoveResolved TakeResolved AttackResolved AbilityResolved CardPlayed CardResolved |
| Traversal | TraversalPassed TraversalStopped TraversalEnded Transported |
| Damage | DamageDealt DamageReceived PieceRemoved |
| Cards | CardEnteredBoard CardLeftBoard CardDiscarded PieceSummoned |
| Turns | TurnStarted TurnEnded StatusExpired ScheduledEventReady |


Legacy names such as on\_move on\_take on\_attack on\_ability on\_pass on\_stop on\_damage\_done on\_damage\_received on\_kill and on\_dead can map to matchers over these event records. Prefer PieceRemoved over separate kill and death state changes while still allowing source side and target side trigger views.

## Trigger definition

struct TriggerDef \{

    event: EventMatcher,

    conditions: Vec\<Condition\>,

    effects: Vec\<Effect\>,

    priority: TriggerPriority,

    limit: Option\<TriggerLimit\>,

\}

## Queue resolution

while let Some(item) = queue.pop\_front() \{

    let emitted\_events = resolve\_item(&mut game, item)?;

    let triggered\_effects = collect\_triggers(&game, &emitted\_events);

    queue.extend(order\_deterministically(triggered\_effects));

\}

## Required safeguards

- Maximum resolution depth or item count per player action

- Trigger limits such as once per event once per action or once per turn

- Stable ordering by priority source type source identifier and definition order

- Event context that retains source targets action id parent event id and affected values

- A transaction or rollback policy for invalid generated effects

## Ballista sequence example

1.  Ability action starts and emits ActionStarted.

2.  Traversal reaches a pawn and emits TraversalPassed.

3.  Damage effect resolves and emits DamageDealt and DamageReceived.

4.  If the damage threshold is reached the piece is removed and PieceRemoved is emitted.

5.  Triggers supplied by the Ballista pawn statuses cards and players are collected and queued in stable order.

### Implementation checklist

\[ \] Define GameEvent with complete source and causal context.

\[ \] Define the deterministic queue ordering contract.

\[ \] Implement trigger limits and a resolution safety cap.

\[ \] Store scheduled effects with due turn owner source and serialized context.

\[ \] Test reflection spawn on removal chained damage and other recursive cases.

\[ \] Produce a readable event trace for debugging and replay tests.

# 14 Turn and game loop

Piece actions and card plays enter the same action pipeline. Turn state tracks remaining actions and temporary changes. The exact phase boundaries determine when timers expire and when triggered effects can request input.

## Recommended turn phases

| **Phase** | **Responsibilities** |
| :-: | :-: |
| Start turn | Advance timers resolve due scheduled work reset acted state compute base and modified actions emit TurnStarted |
| Action phase | Accept PieceAction or PlayCard intents validate pay costs resolve effects and drain the event queue |
| End turn | Emit TurnEnded process end turn statuses expire temporary modifiers and transfer priority to the next player |


## Action costs

struct ActionCost \{

    actions: u32,

    mana: u32,

    card\_costs: Vec\<CardCost\>,

\}

Example defaults may be Move one action Attack one action Ability one action plus mana Summon one action plus mana and Utility zero actions plus mana. These are balance choices and should remain data driven where possible.

## Input continuation

Choice effects and multi stage abilities may require more player input. Model resolution as a state machine that can pause with a PendingChoice token. Do not store closures. The token records allowed options action context and which continuation to resume.

### Implementation checklist

\[ \] Define TurnState and temporary modifier cleanup.

\[ \] Define phase specific valid intents.

\[ \] Implement PendingChoice for branch selection and multi target actions.

\[ \] Decide whether due scheduled events resolve before or after TurnStarted triggers.

\[ \] Decide whether statuses decrement at start or end of owner turn.

\[ \] Test extra action cards and reset acted state interactions.

# 15 RON assets and validation

RON is a good fit because Rust enums map naturally to nested declarative definitions. Asset files should assemble generic primitives and remain free of arbitrary algorithms. Complex mechanics should use a small named primitive implemented and tested in Rust.

## Representative piece asset

(

    id: "archer",

    display\_name: "Archer",

    tags: \[Biological\],

    base\_stats: (transportable: Some(3)),

    action\_rules: \[

        (

            kind: Move,

            target: (origin: Source, pattern: TaxicabRange(2), filters: \[Empty\]),

            costs: (actions: 1, mana: 0),

            effects: \[MovePiece(Source, SelectedTarget)\],

        ),

        (

            kind: Attack,

            target: (origin: Source, pattern: TaxicabRange(6), filters: \[Enemy, Occupied\]),

            costs: (actions: 1, mana: 0),

            effects: \[Damage(SelectedTarget, 1, Attack)\],

        ),

    \],

)

## Representative on board card

(

    id: "blood\_pact",

    kind: OnBoard,

    cost: (actions: 0, mana: 2),

    triggers: \[(

        event: PieceRemoved,

        conditions: \[EventPiece(HasTag(Demonic))\],

        effects: \[AddMana(Owner, 1)\],

        priority: Normal,

    )\],

)

## Loader validation

- Unique identifiers and valid cross references

- Valid ranges with minimum no greater than maximum

- Nonempty required direction and effect lists

- Target references used only when the action declares compatible targets

- Modifier operations supported by the selected rule type

- No negative effective costs or impossible target counts

- Trigger and scheduled effect definitions contain serializable context

- Content version and migration rules for future schema changes

## Asset workflow

- Deserialize into input schema types.

- Run structural validation and cross reference validation.

- Normalize pattern aliases and default fields.

- Compile definitions into immutable runtime registries.

- Emit readable diagnostics that include file path definition id and field path.

### Implementation checklist

\[ \] Create serde types for the smallest playable subset.

\[ \] Add schema version fields before distributing content files.

\[ \] Implement diagnostics that report multiple errors in one load.

\[ \] Add golden RON parsing tests for every primitive.

\[ \] Add a command that validates all assets without starting the game.

# 16 Suggested Rust architecture

Keep rule definitions independent from presentation and input. The engine accepts intents and returns state changes pending choices and event traces. A renderer or game client translates those results into highlights animations and prompts.

| **Module** | **Responsibility** |
| :-: | :-: |
| geometry | Pos directions orientation bounds and normalized pattern target generation |
| content | Serializable definitions registries validation normalization and content versioning |
| state | Board pieces players cards zones turn state death records statuses and scheduled work |
| targeting | Target origins filters counts stable target resolution and selection validation |
| rules | Conditions costs action validation effective tags and stat queries |
| effects | Effect execution traversal forced movement revival and state mutation |
| modifiers | Selector matching priority stacking lifetimes and effective definition construction |
| events | Events trigger matching queue scheduling safety caps and readable traces |
| commands | Player intents pending choices resolved actions undo records and replay entries |
| client adapter | Legal target highlights user prompts animations and mapping entity ids to visuals |


## State mutation strategy

For early development, execute a validated action into an explicit list of operations and apply them through one state mutation layer. Record inverse operations or snapshot boundaries if undo is required. Avoid allowing content definitions or UI code to mutate board state directly.

## Determinism requirements

- Stable ordering for board scans targets triggers and modifier application

- One seeded RNG owned by match state

- Every random result recorded in the action or event trace

- Identifier based references instead of memory addresses

- No dependence on HashMap iteration order during resolution

### Implementation checklist

\[ \] Define crate or module boundaries before implementing content specific abilities.

\[ \] Keep the engine free of rendering framework types.

\[ \] Use stable ordered collections or explicit sorting at rule boundaries.

\[ \] Define serialization for complete match state pending choices and scheduled work.

\[ \] Add replay tests that compare final state and event trace hashes.

# 17 Implementation roadmap

The phases below intentionally delay the most complex traversal cards and recursive interactions until the core action and event contracts are stable.

| **Phase** | **Build** | **Completion evidence** |
| :-: | :-: | :-: |
| Phase 1 Geometry | Pos directions orientation board bounds deterministic patterns | Pawn rook bishop knight target generation tests |
| Phase 2 Core actions | Piece instances Move Take Attack damage removal acted state turn actions | Small playable classical subset |
| Phase 3 Content | RON archetypes registry validation normalized patterns | Classical pieces load entirely from assets |
| Phase 4 Effects | Abilities conditions costs statuses simple effects | King Queen Witch Imp and Warlock style abilities |
| Phase 5 Events | Queue triggers scheduled effects causal logs | Mandragora Tesla Tower Portal and Demonic death mana |
| Phase 6 Cards | Deck hand discard on board zones summon and utility cards | Summon Ogre Forced March Fire Ice |
| Phase 7 Modifiers | Selectors controlled operations stacking and lifetimes | Royal Decree and summon augments |
| Phase 8 Advanced movement | Traverse forced movement collision revival pending choices | Ballista Ram Catapult Ogre Oni Paladin Necromancer |
| Phase 9 Reliability | Undo save load replay fuzzing performance and diagnostics | Deterministic long match tests and asset validation command |


## Minimum playable milestone

- Square board with two players and forward orientation

- Pawn rook bishop knight queen and king loaded from RON

- Move and Take actions with legal target highlighting

- One action per turn plus acted state

- Damage and removal with Tough one default

- Deterministic action log and unit tests

## Minimum card milestone

- Deck hand discard and on board zones

- One summon card with adjacency placement

- One utility card that adds actions

- Fire and Ice on board cards that unlock Magician branches

- One trigger card and one controlled cost modifier

# 18 Verification strategy

## Unit tests

- Every relative direction for every forward orientation

- Every pattern at board edges with blockers and self targeting

- Target filters for ownership occupancy tags state and tiles

- Condition failures and structured error messages

- Action semantics for Move Take Attack Ability and PlayCard

- Status application duration stacking and expiration

- Modifier selection ordering stacking and floors

- Trigger ordering limits and resolution cap

## Scenario tests

- Pawn can move forward two on later turns if that remains the rule and takes only diagonally.

- Heroic rejects Attack but accepts Take and Ability according to the current table.

- Immune rejects Ability but accepts Take and Attack according to the current table.

- Ballista damages pass targets and stops before an equal defense blocker without damaging it.

- Ram damages itself and the equal defense blocker when stopped.

- Summon card offers every unique empty FullStep square adjacent to friendly pieces.

- Removing Fire from the on board zone immediately removes Magician fire availability.

- Blood Pact gains mana from a Demonic removal exactly once.

- A replay with RandomRay reproduces the same chosen direction and final state.

## Property and fuzz tests

- Generated targets are always within board bounds and contain no duplicates.

- SymmetricalLeap is invariant under the intended rotations and reflections.

- Valid resolved effects never leave two pieces occupying the same exclusive square.

- Event resolution always terminates within the configured cap.

- Serialize then deserialize preserves match state and pending choices.

## Performance tests

- Legal action generation for every piece on a dense board

- Modifier collection with many on board cards

- Trigger matching during large chained resolutions

- AI search workloads using cloned or incrementally reversible state

# 19 Open design decisions

| **Area** | **Decision to finalize** |
| :-: | :-: |
| Health | Does ordinary Tough equal one implicitly and does death occur at Damage greater than or equal to Tough |
| Take | Does the attacker move only when the target is removed and what happens if a trigger prevents removal |
| Immunity | Confirm exact receive matrix for Immune Heroic Invulnerable and self effects |
| Ice | Merge with Deactivate or give it distinct removal stacking or interaction rules |
| Status timing | Decrement at owner turn start owner turn end or global round boundary |
| Scheduled work | Resolve due work before or after TurnStarted triggers |
| Cards | Which card kinds consume actions and can cards be played outside the action phase |
| On board cards | Are they unique can duplicates stack and how are they removed |
| Modifiers | Exact priority layers and conflict rules |
| Summoning | Whether a summoned piece may act immediately |
| Promotion | Transform the pawn instance or remove it and spawn a new instance |
| Revival | Which state statuses damage cooldowns and links survive revival |
| Forced movement | Collision order board edge behavior and ownership restrictions |
| Rook ability (resolved) | Initial centered 5×5 square (halfside 2), all rooks including caster; deterministic front-to-back capture-or-move, no recursive recruitment |
| Win condition | King removal checkmate objective cards or another victory system |


Each decision should become a short rules test before related content is considered implemented. This keeps balance changes visible and prevents hidden behavior from accumulating in effect handlers.

# 20 Master implementation checklist

## Foundations

\[ \] Square board contract written and tested

\[ \] Coordinates bounds and orientation complete

\[ \] Pattern aliases normalize to deterministic runtime patterns

\[ \] Random choices use match RNG and are logged

## Rules

\[ \] Target origins filters and counts implemented

\[ \] Conditions and structured validation errors implemented

\[ \] Move Take Attack Ability and PlayCard remain distinct intents

\[ \] Effects mutate state through one execution layer

\[ \] Pending choices support branch specific input

## Pieces

\[ \] Archetype and instance separation complete

\[ \] Tags stats state and statuses use separate models

\[ \] All catalogue rows have validated RON assets

\[ \] Every ability has a generic decomposition or documented custom primitive

## Cards and modifiers

\[ \] Deck hand discard and on board zones implemented

\[ \] Summon utility and on board lifetimes tested

\[ \] Modifier selectors operations priorities and stacking documented

\[ \] At least one augment changes a card without mutating its base definition

## Events

\[ \] Event queue ordering is deterministic

\[ \] Triggers share one abstraction across pieces cards statuses and players

\[ \] Scheduled work survives save and load

\[ \] Resolution caps and trigger limits prevent infinite chains

## Quality

\[ \] All open decisions required by the milestone are resolved

\[ \] Unit scenario property and replay tests pass

\[ \] Asset validator reports useful file and field diagnostics

\[ \] Complete matches serialize reload and replay deterministically

\[ \] Performance budgets exist for legal move generation and event resolution

## Definition of done for a mechanic

1.  The rule has a written semantic contract and any ambiguous interaction is resolved.

2.  The content can be represented in RON or has a documented custom Rust primitive.

3.  Validation rejects invalid definitions with a useful error.

4.  Unit and scenario tests cover success edge cases and failure conditions.

5.  Resolution emits a readable deterministic event trace.

6.  Save load undo or replay behavior is verified as applicable.


### Rook throw and completed Paladin choices

Rook `throw` selects **all rooks of either owner in the initial 5×5 square
centered on the caster (halfside 2), including the caster**. It does not select
other pieces or recursively recruit rooks outside that square. Choose an adjacent
orthogonal square for direction. Resolve front to back, breaking ties by entity
ID. Each rook tries to capture the first enemy on its ray with ordinary Take
protection and one damage. A removed target permits landing on its square;
otherwise the rook moves to the last empty square before the blocker, or the
board edge when unobstructed. Friendly pieces and Invulnerable enemies block;
no empty space means no movement. A surviving damaged enemy also stops the rook.
Friend/enemy is relative to each moving rook. Selected rooks are forcibly moved
even if previously acted or disabled and are marked acted; only the caster pays
one action, zero mana. The caster must satisfy normal ability eligibility.
Selection, ordering, damage, movement and serialization are deterministic.

Paladin now offers `smite`, `ward`, and `revive`, each costing one action and one
mana and consuming its matching on-board card. Smite deals one damage to an
enemy Demonic piece anywhere, respecting ability protection. Ward retains its
friendly Invulnerable status for five affected-owner turns. Revival places the
latest unclaimed friendly death on any empty square as a fresh, full-health,
acted instance with normal archetype tags (not Undead), and records its revival
link. Failed validation consumes neither cards nor resources. Attack Demonic
and Revive are OnBoard cards costing three and four mana respectively; both are
in the starter deck, card demo, and preloaded ability demo.
