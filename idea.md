# Ideas
Here is where i take notes on ideas and concepts either stablished or new.

# Main Concepts

## Direction and Subdirection

Direction is North, South, East and West. Subdirection is Direction and any of the usual combinations. These are based on the absolute reference system.

Note that almost all directions are written in a clockwise sense, starting at 0 (North). This is just for writting and reading purposes, nothing else.

Table of Directions
| Direction | X  | Y  |
| --------- | --- | --- |
| N         | 0  | 1  |
| E         | 1  | 0  |
| S         | 0  | -1 |
| W         | -1 | 0  |

Table of Subdirections
| Direction | X  | Y  |
| --------- | --- | --- |
| N         | 0  | 1  |
| NE        | 1  | 1  |
| E         | 1  | 0  |
| SE        | 1  | -1 |
| S         | 0  | -1 |
| SW        | -1 | -1 |
| W         | -1 | 0  |
| NW        | -1 | 1  |

## Forward and Relative Directions
Some pieces (like pawn) need a definition of "forward".

Forward is defined the preferred `Direction` (maybe later will be subdirection or something else). Therefore there are 4 possible forwards. For 1v1 chess, it aligns with the normal understanding (white pawns go up, black pawns go down). For 4-player, it also aligns with the expected idea.

Table of forwards and relative directions `RelDirection`:
| Forward | Backwards | Left | Right |
| ------- | --------- | ---- | ----- |
| N       | S         | W    | E     |
| E       | W         | N    | S     |
| S       | N         | E    | W     |
| W       | E         | S    | N     |

You could define relative subdirections using the relative direction's first letter, for example, backwards-left is BL and for forward=N BL=SW.

Table of relative subdirections `RelSubDirection`:
| F | B | L | R | FR | BR | BL | FL |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N | S | W | E | NE | SE | SW | NW |
| E | W | N | S | SE | SW | NW | NE |
| S | N | E | W | SW | NW | NE | SE |
| W | E | S | N | NW | NE | SE | SW |

### 3-Player chess discussion

Also the limitation are obvious, for example 3-player chess cannot be represented with this system, but I belive this is also because of the weirdeness and variety of 3-player chess boards. Some use hexagonal cells, some, distorted squares, and others, triangular cells.

For these three cases, i belive:
1. For hexagonal cells, its a no-go, the concept of subdirection doesn't exist, as there are only 6 directions relatives to each cell, so the definitions of movement for things like rook (moves into every direction, aka, N, E, S, W) and bishop (moves into every subdirection that is not a direction, aka, NE, SE, SW, NE) fall apart.
2. For triangular cells, they are just weird, there can be definitions for subdirections and directions, but the breaking of the symmetry on each cell make it feel weird.
3. For distorted squares, the main issue is the special move features and the center 6 tiles (all being a distorted square, sharing a point).

The first two will never be supported. The distorted squares case could be considered in the future.

## Patterns
Patterns main function is to check if a piece can do a certain action from a tile A to a tile B. The end tile is `end`, the starting tile is `from`.

| Pattern                       | Needed information                | Description |
| ----------------------------- | -------------------------         | --- |
| SelfOnly                      | None                              | only if `end` == `from` |
| Ray(min-max, subdirections)   | Range and list of `SubDirection`  | Casts a Ray from min to max for each subdirection, including max, if it collides with any piece or the end of the board, the ray ends, the `end` square is valid in any square that the ray reach. At distance 0, the only valid square is itself, and this is a non-action for move, take, and attack, so, Ray(0-5) and Ray(1-5) behave the same for all cases, with the except of abilities, if they use a Ray and can cast on itself. |
| InfiniteRay(subdirections)    | List of `SubDirection`            | The same as above with min=0, max=infinty. |
| Step(subdirections)           | List of `SubDirection`            | Can be considered a ray with min=1, max=1, `end` square is valid if it is `from` + subdirection for any subdirection |
| FullStep                      | None                              | The same as above with the list being [N, NE, E, SE, S, SW, W, NW], aka, all subdirections
| Leap(positions)               | List of `Position`                | `end` square is valid if it is `from` + position for any position |
| SymmetricalLeap(positions)    | List of `Position`                | Same as above but positions is the extended list such that, for every (x,y) position, it is considered all (x,y),(-x,y),(x,-y),(-x,-y),(y,x),(-y,x),(y,-x) and (-y,-x) |
| DiagonalLeap(numbers)         | list of numbers                   | Same as above but for every x in numbers for the position (x,x), therefore only extending to (x,x),(-x,x),(x,-x),(-x,-x).|
| RelativeRay(min-max, relsubdirections)| Range and list of `RelSubDirection`| The same as Ray after translating from relative to absolute subdirections.|
| RelativeInfiniteRay(relsubdirection) | List of `RelSubDirection`  | The same as InfiniteRay after translating from relative to absolute subdirections.|
| RelativeStep(relsubdirections)       | List of `RelSubDirection`  | The same as Step after translating from relative to absolute subdirections.|
| EndOfBoard(reldirection)             | A `RelDirection`        | Only valid if `end` is the end of the board in a given direction.|
| RandomRay(max)                       | Maximum range           | Rays into a random direction. The random direction is determined per movement, so after moving one piece the random direction is randomized again.|
| TaxicabRange(d)                       | A distance d          | `end` is only valid if it is withing a taxicab distance of d or less from `from`.|
| AreaSquare(d)                         | A distance d          | `end` is only valid if it is withing a square distance of d or less from `from`.|

Note that patterns can have some intersections, the idea should be to use the simplest pattern that satisfy the condition, such that they can be optimized to save on computing time.

# Pieces
Some tags written into "types" are "property" in the game. The difference between types and properties is that types function more as a label while properties are storage data. Also, types don't have effect for undead units while properties do apply to undead units.

The $\mathcal{T} = \mathcal{M}$ means that take and move is the same pattern. $\cancel{\ \mathcal{A}\ }$ Means that it can't attack. $mathcal{T}$ is used for take, $mathcal{M}$ for move and mathcal{A} for attack.

## Classical
These are the classical chess pieces, they behave a bit different. Mainly the pawn always can move forward two tiles.

| id     | Move ($\mathcal{M}$)                      | Take ($\mathcal{T}$)        | Attack ($\mathcal{A}$)     | Ability      | Types |
| --- | --- | --- | --- | --- | --- |
| pawn   | RelativeRay(0-2, [F])                     | RelativeStep([FL, FR])      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| knight | SymmetricalLeap([(1, 2)])                 | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(3) |
| bishop | InfiniteRay([NE, SE, SW, NW])             | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(2) |
| rook   | InfiniteRay([N, E, S, W])                 | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| queen  | InfiniteRay([N, NE, E, SE, S, SW, W, NW]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Hero |
| king   | FullStep                                  | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Hero, Immune |

## Starting
These are the starting pieces that the board starts with.

| id            | Move ($\mathcal{M}$)                      | Take ($\mathcal{T}$)            | Attack ($\mathcal{A}$)     | Ability      | Types |
| --- | --- | --- | --- | --- | --- |
| super_pawn    | RelativeRay(0-2, [F]) & RelativeStep([FL, FR]) | FRelativeRay(0-1, [F]) & RelativeStep([FL, FR]) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Immune, Trans(2) |
| crazy_pawn    | RandomRay(2)                              | $\mathcal{T} = \mathcal{M}$     | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| shield_bearer | RelativeRay(0-2, [F])                     | RelativeStep([FL, FR])          | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| builder       | DiagonalLeap([2])                         | Step([NE, SE, SW, NW])          | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(3) |
| wall          | $\cancel{\ \mathcal{M}\ }$                | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\times$     | Struct, Imp(3) |
| cannon        | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | AreaSquare(5)              | $\times$     | Struct |
| catapult      | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct, Strength(3) |
| ship          | Ray(0-3, [N, NE, E, SE, S, SW, W, NW])    | FullStep                        | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| tesla_tower   | Step([N, E, S, W])                        | $\mathcal{T} = \mathcal{M}$     | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| archer        | TaxicabRange(2)                           | $\cancel{\ \mathcal{T}\ }$      | TaxicabRange(6)            | $\times$     | Bio, Trans(3) |
| ballista      | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct, Strength(2) |
| ram           | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct, Strength(4) |
| warlock       | Ray(0-2, [NE, SE, SW, NW])                | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Trans(5), Demonic, Immune |
| paladin       | InfiniteRay([N, NE, E, SE, S, SW, W, NW]) | $\mathcal{T} = \mathcal{M}$     | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(4), Hero, Immune |
| magician      | Ray(0-2, [N, E, S, W])                    | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(4), Hero, Immune |

## Demonic
These are units summoned by the portal that the warlock creates.

| id | Move ($\mathcal{M}$) | Take ($\mathcal{T}$) | Attack ($\mathcal{A}$) | Ability | Types |
| --- | --- | --- | --- | --- | --- |
| basilisk    | InfiniteRay([NE, SE, SW, NW])                       | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon |
| dragon      | SymmetricalLeap([(1, 2)]) & FullStep                | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\times$     | Immune, Hero, Life(3) |
| gargoyle    | Ray(0-5, [N, E, S, W])                              | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\times$     | Demon |
| golem       | TaxicabRange(2)                                     | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\times$     | Demon, Hero, Life(3) |
| imp         | SymmetricalLeap([(1, 2)])                           | $\cancel{\ \mathcal{T}\ }$        | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Trans(1) |
| mandragora  | FullStep                                            | $\cancel{\ \mathcal{T}\ }$        | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Trans(1) |
| mermaid     | SymmetricalLeap([(1, 2)]) & FullStep                | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Bio, Trans(3) |
| necromancer | Ray(0-2, [N, E, S, W])                              | $\cancel{\ \mathcal{T}\ }$        | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon |
| ogre        | TaxicabRange(2)                                     | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Life(2) |
| oni         | Ray(0-5, [N, E, S, W]) & SymmetricalLeap([(1, 2)])  | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Bio |
| portal      | $\cancel{\ \mathcal{M}\ }$                          | $\cancel{\ \mathcal{T}\ }$        | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon |
| spider      | SymmetricalLeap([(1, 2)])                           | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Bio, Trans(3) |
| spider_egg  | $\cancel{\ \mathcal{M}\ }$                          | $\cancel{\ \mathcal{T}\ }$        | $\cancel{\ \mathcal{A}\ }$ | $\times$     | Demon, Bio, Trans(1)|
| succubus    | InfiniteRay([NE, SE, SW, NW])                       | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon, Trans(2) |
| witch       | Ray(0-5, [N, E, S, W]) & FullStep                   | $\mathcal{T} = \mathcal{M}$       | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Demon |

# Abilities
Here is a list of abilities for each piece. The generic ability type is explain below. The Info column is the info that the player needs to give for the ability to work. Parameters in an ability are listed below.

| Piece         | Generic Ability Type   | Info      | Description                                       |
| ------------- | ---------------------- | --------- | ------------------------------------------------- |
| pawn          | Spawn                  | Piece     | Promotion, Spawn the given piece on same position |
| knight        | Spawn                  | None      | Spawns two pawns at each side (left and right)    |
| bishop        | Move                   | Pos       | Moves N, E, S or W one square                     |
| rook          | None                   | Direction | "Throws" all adjacent towers (recursively) into a direction. It stops at either the end of the board or taking a piece |
| queen         | Move                   | Pos       | Moves like a knight                               |
| king          | Move                   | Pos       | Moves in a square with range = 5, it can only do it once per game |
| super_pawn    | RemoveEffect           | Pos       | Removes all effects of a piece, if it can. In a square of distance 2.|
| crazy_pawn    | Kill & Event(TakeCard) | None      | Kills itself and takes 2 cards next turn          |
| shield_bearer | AddType                | None      | Adds 1 Impenetrable to Impenetrable pieces, Adds the Impenetrable(0) type to non-Impenetrable pieces.|
| builder       | Spawn                  | Direction | Spawns 3 walls in F, FL, FR, using forward as the given direction. See interaction between Impenetrable and Strength for more info.|
| catapult      | Transport      | Direction, SubDirection, range | Throws a nearby piece (given by subdirection) into a given direction given tiles. The throwable piece needs to be transportable for the catapult strength such that `transportable <= strength` |
| ship          | Damage                 | None      | Damages all 6 subdirections except forwards and backwards.|
| tesla_tower   | Event(AddEffect)       | None      | After 2 turns, deactivate every enemy piece with type structure for 6 turns.|
| ballista      | RayAbility             | Direction | Damages all pieces in the given direction with a maximum range, see interaction between Impenetrable and Strength for more info.|
| ram           | RayAbility             | Direction | Damages all pieces in the given direction with infinity range, it damages itself and the blocker only if stopped.|
| warlock       | Spawn                  | None      | Spawns a portal at all buildable, empty and magic locations on a FullStep Pattern.|
| paladin       | Choice(Damage, AddEffect, Revive) | Pos | 1. Do damage to any demonic unit in the board, 2. Add invulnerable effect for 5 turns to a piece, 3. Revive the last friendly dead piece on the empty square.|
| magician      | AddEffect              | None      | Applies fire and ice to all enemies. The ability to apply fire and ice depends if the player has played those cards (Card::Ice or Card::Fire)(they stay on board).|
| basilisk      | AddEffect              | None      | Deactivates N, E, S, W in a Ray with min=3, max=10, deactivates the first hitted enemy piece in each direction for 3 turns.|
| imp           | TakeCard               | None      | Takes a card (low cooldown no mana cost).|
| mandragora    | Event(AddMana)         | None      | Adds one mana next turn and next to that 2 mana more. |
| mermaid       | ModifyEvent            | Event     | If close to any portal, can reduce 2 turns the selected friendly summoning event.|
| necromancer   | Revive                 | Position  | Revives the last friendly dead piece, adding the Undead type which overrules Immune and Heroic. The pattern to place the piece is Taxicab(3).|
| ogre          | None                   | Subdirection | Throws a nearby (FullStep) piece given by the subdirection. Throws that piece in the same direction 3 tiles. If it hits other piece in the process, both take damage and the ability ends.|
| oni           | MoveRayAbility         | Subdirection| Moves into the given subdirection in a ray pattern with infinity range trying to find a Heroic piece. If it finds or it is stopped, it is placed on the empty square by the given subdirection, if not, it stays in the last empty space.|
| portal        | Event(Spawn)           | Piece, Subdirection | Spawn the given piece on the given subdirection after a while (depending on the piece), can only spawn again after the event expires. |
| spider        | Spawn                  | None      | Places one spider_egg in front of the spider, the spider_egg eclosionates after a while and cannot do anything.|
| succubus      | AddEffect              | Position  | Deactivates any biological unit in a TaxicabRange(3).|
| witch         | Damage                 | None      | Damages all in a FullStep pattern.|

Each type has a description:

1. Spawn: spawns a given piece archetype in the entirety of a given pattern.
2. Kill: kills all pieces in a given pattern.
3. Damage: damage all pieces in a given pattern.
4. Move: can move in a given pattern.
5. Event: Registers one or more events to be resolved in the given turns.
6. TakeCard: takes cards to the player hand from the personal deck.
7. AddProperty: Adds a given property to all pieces in a given pattern.
8. AddType: Adds a given property to all pieces in a given pattern.
9. AddEffect: Adds a given property to all pieces in a given pattern.
10. RemoveEffect: Adds a given property to all pieces in a given pattern.
11. AddMana: Adds mana to the player.
12. Transport: moves other piece such that `transportable <= strength`
13. RayAbility: damages all pieces in the given Ray pattern, stopping when `impenetrable >= strength`. It can damage the stopping piece or itself, depending on the given configuration.
14. MoveRayAbility: Moves in the given Ray pattern, stopping when a piece is `impenetrable >= strength` or the given type is founded
15. Choice: Selects one of many choices. $\cancel{If they require info, they need to be the same info (or maybe not and rust can handle different types of info as they are an enum)}$
16. ModifyEvent: modifies an event, either by adding or removing cd.
17. Revive: Revives a piece from the death pile.

Paladin and Magician requiere Cards on board to use their abilities. And paladin's ability makes him throw away the card ability.


# Types and Properties
Here is a list for all the types and properties that pieces have / could have.

| Name              | Type or Prop | Description
| --- | --- | --- |
| Biologic          | Type | Tags if a piece is biologic.
| Structure         | Type | Tags if a piece is a structure.
| Demonic           | Type | Tags if a piece is demonic, demonic pieces get mana when killed.
| Undead            | Type | Tags if a piece is undead (revived by a necromancer). Undead pieces have other types nullyfied.
| Transportable(n)  | Type | Tags if a piece is transportable and the transport cost.
| Impenetrable(n)   | Type | Tags if a piece is impenetrable and its defense value.
| Immune            | Type | Abilities don't affect this piece.
| Heroic            | Type | Attacks don't affect this piece.
| Tough(n)          | Type | How many times they need to get taken/attacked, it has its base "health".
| AbilityUsed(b)    | Prop | Stores if the ability of the piece has been used or not.
| Taken(n)          | Prop | How many times has this piece been taken (its max is `Tough` value).
| Pieces([piece])   | Prop | Stores the pieces that have link with this piece (like necromancer revivals).
| Strength(n)       | Prop | How much strength the ability has.

Note that a immune and heroic piece can only be damage by taking.

There are some direct relationship between some of these. Their relationship is explained below.

## Impenetrable and Strength
This section is mainly for: Ram, Balista, Builder(Wall), ShieldBearer.

These two are opposites. The idea is that some abilities may needed to be blocked before it is stopped. The basic formula is:

`defense >= strength`

Here, defense is the impenetrable ammount (number in rust enum `Type::Impenetrable(usize)`), and strength is the strength ammount (number in rust enum `Property::Strength(usize)`)

If it is true, the ability is stopped. In case of a Balista, the ability stops and doesn't do any more harm; in case of a Ram, the ability kills it defender and the ram.

So, there needs to be the following things.

1. RayAbility
2. Condition for stopping 
3. List of after effects

The logic is simple:

1. Raycast from the position to the direction (or subdirection)
2. Stop the raycast at end of board or when it finds an impenetrable that `defense >= strength`
3. Depending on the reason of the stop, follows:
    * If end of board: do 1 ability damage to all pieces in that raycast. In case of the Ram, put it at the end of the board.
    * If impenetrable: do 1 ability damage to all pieces in that raycast, and:
        * Balista: don't do damage to the impenetrable piece.
        * Ram: do damage to the impenetrable piece and itself
4. Execute all `on_action_received` in the order that the raycast was cast (from closest to starting position to furthest)
5. Because they are abilities, they do not do damage to `Immune` pieces, but they don't stop the ray either, unless they are impenetrable enough.

A table for more context.

| Piece  | Defender | Itself |
| ---    | --- | --- |
| Ram    | Damage | Damage |
| Balista| Nothing| Nothing|

## Taken and Tough

A unit with `Tough` as a type will instanciate the piece with `Taken` with value 0. 

# Status Effects
Some abilities afflict status effects, here are them.

| Name | Effect |
| --- | --- |
| Deactivate(time)      | Cannot do any action during time
| Fire(time)            | Takes 1 damage after time expires
| Ice(time)             | Cannot do any action during time
| Invulnerability(time) | Cannot receive any action during time

# Actions, Pre-Actions and Post-Actions
This section will define the types of actions that there are, their difference, and the effect that `Type` and `Property` have, either in the ability to make the action or the after effects.

## Classes of actions
The `?` means that the parameter could never used. `AbilityInfo` is a rust enum.

| Name    | Parameter 1 ($P_1$) | Parameter 2 ($P_2$) | Description                                                        | Requirements |
| ----    | ------------------- | ------------------- | -----------                                                        | ------------ |
| Move    | Position            | Position            | Moves the piece from $P_1$ to $P_2$                                | $P_2$ empty. |
| Take    | Position            | Position            | Damages the piece on $P_2$, if kills, it moves from $P_1$ to $P_2$ | $P_2$ occupied with enemy. |
| Attack  | Position?           | Position            | Damages the piece on $P_2$                                         | $P_2$ occupied with enemy. |
| Ability | Position?           | AbilityInfo?        | Applies the effect of the ability                                  | Mana, Cooldown, AbilityUsed (for one time abilities) and other information depending on the class of the ability. |

Actions can be done by a piece if the following conditions are met:

1. It's color its of the current player color.
2. The piece hasn't acted before. There are effects, cards or abilities that can reset this, effectively allowing a piece to move twice a turn.
3. The player has more than one remaining movements. Normal chess has one movement per turn, cards and abilities can increase the max movements per turn, either temporally or permanently.
4. The piece can do the given action. This is both if the piece can, for example, attack (some pieces can, someother can't), and whenever the effects or properties allows the piece to do it.
5. The piece receiving the action can receive the action. For example, Hero pieces cannot receive attacks.

## Effects of Type, Property and Effect
The following table details the interactions of `Type`, `Property` and `Effect` with the action system.

| Class    | Name                   | Can do?               | After do              | Can receive?          | After receiving       | Linked to     |
| -------- | ---------------------- | --------------------- | --------------------- | --------------------- | --------------------- | ------------- |
| Effect   | Deactivate(time)       | Nothing               | $\times$              | Everything            | $\times$              | $\times$      |
| Effect   | Fire(time)             | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Effect   | Ice(time)              | Nothing               | $\times$              | Everything            | $\times$              | $\times$      |
| Effect   | Invulnerability(time)  | Everything            | $\times$              | Nothing               | $\times$              | $\times$      |
| Type     | Biologic               | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Type     | Structure              | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Type     | Demonic                | Everything            | $\times$              | Everything            | $\times$              | on_dead       |
| Type     | Undead                 | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Type     | Transportable(n)       | Everything            | $\times$              | Everything            | $\times$              | on_transport  |
| Type     | Impenetrable(n)        | Everything            | $\times$              | Everything            | $\times$              | on_stop       |
| Type     | Immune                 | Everything            | $\times$              | Take and Attack       | $\times$              | $\times$      |
| Type     | Heroic                 | Everything            | $\times$              | Take and Ability      | $\times$              | $\times$      |
| Type     | Tough(n)               | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Property | AbilityUsed(b)         | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Property | Taken(n)               | Everything            | $\times$              | Everything            | $\times$              | on_take & on_take_received |
| Property | Pieces([piece])        | Everything            | $\times$              | Everything            | $\times$              | $\times$      |
| Property | Strength(n)            | Everything            | $\times$              | Everything            | $\times$              | on_pass       |

## Events related to Actions

There are multiple events, they are listed below:

| Name                  | Triggered after:                  |
| -------------         | --------------------------------- |
| on_stop               | `impenetrable >= strength` for the piece defending a penetrating attack   |
| on_pass               | `impenetrable < strenght` for the piece doing a penetrating attack        |
| on_move               | move action is done                                                       |
| on_take               | take action is done                                                       |
| on_attack             | attack action is done                                                     |
| on_ability            | ability action is done                                                    |
| on_take_received      | take action is received                                                   |
| on_attack_received    | attack action is received                                                 |
| on_ability_received   | ability action is received                                                |
| on_damage_done        | done damage (via any action)                                              |
| on_damage_received    | damage received (via any action)                                          |
| on_kill               | done enough damage to kill (via any action)                               |
| on_dead               | received enough damage to be killed (via any action)                      |

Events should be triggered from top to bottom

## Example

If a balista is doing its ability in this example board.

B____P_

With B being the balista and P a pawn, the triggers should be:

1. on_ability (from the Balista, when starting the ability, before it even raycasts)
2. on_pass (from the Balista, when the ray reaches the Pawn)
3. on_ability_received (from the Pawn)
4. on_damage_done (from the Balista, its ability is of damage type)
5. on_damage_received (from the Pawn)
6. on_kill (from the Balista)
7. on_dead (from the Pawn)