# Ideas
Here is where i take notes on ideas and concepts either stablished or new.

# Pieces
Some tags written into "types" are "property" in the game. The difference between types and properties is that types function more as a label while properties are storage data. Also, types don't have effect for undead units while properties do apply to undead units.

## Classical
These are the classical chess pieces, they behave a bit different. Mainly the pawn always can move forward two tiles.

| id     | Move ($\mathcal{M}$)                      | Take ($\mathcal{T}$)        | Attack ($\mathcal{A}$)     | Ability      | Types |
| --- | --- | --- | --- | --- | --- |
| pawn   | Forward(2)                                | ForwardDiagonal(0)          | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| knight | SymmetricalLeap([(1, 2)])                 | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(3) |
| bishop | InfiniteRay([NE, SE, SW, NW])             | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(2) |
| rook   | InfiniteRay([N, E, S, W])                 | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| queen  | InfiniteRay([N, NE, E, SE, S, SW, W, NW]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Hero |
| king   | FullStep                                  | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Hero, Immune |

## Starting
These are the starting pieces that the board starts with.

| id            | Move ($\mathcal{M}$)                      | Take ($\mathcal{T}$)            | Attack ($\mathcal{A}$)     | Ability      | Types |
| --- | --- | --- | --- | --- | --- |
| super_pawn    | Forward(2) & ForwardDiagonal(1)           | Forward(1) & ForwardDiagonal(0) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Immune, Trans(2) |
| crazy_pawn    | RandomRay(2)                              | $\mathcal{T} = \mathcal{M}$     | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| shield_bearer | Forward(2)                                | ForwardDiagonal(0)              | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| builder       | DiagonalLeap(2)                           | Step([NE, SE, SW, NW])          | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(3) |
| wall          | $\cancel{\ \mathcal{M}\ }$                | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\times$     | Struct, Imp(3) |
| cannon        | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | AreaSquare(5)              | $\times$     | Struct |
| catapult      | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| ship          | Ray(0-3, [N, NE, E, SE, S, SW, W, NW])    | FullStep                        | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| tesla_tower   | Step([N, E, S, W])                        | $\mathcal{T} = \mathcal{M}$     | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| archer        | TaxicabRange(2)                           | $\cancel{\ \mathcal{T}\ }$      | TaxicabRange(6)            | $\times$     | Bio, Trans(3) |
| ballista      | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| ram           | Step([N, E, S, W])                        | $\cancel{\ \mathcal{T}\ }$      | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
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
5. Because they are abilities, they do not do damage to `Immune` pieces, but they don't stop the ray either.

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

| Class    | Name                   | Can do?               | After do              | Can receive?          | After receiving       | 
| -------- | ---------------------- | --------------------- | --------------------- | --------------------- | --------------------- |
| Effect   | Deactivate(time)       | 
| Effect   | Fire(time)             | 
| Effect   | Ice(time)              | 
| Effect   | Invulnerability(time)  | 
| Type     | 
| Type     | 
| Type     | 
| Type     | 
| Type     | 
| Type     | 
| Type     | 
| Type     | 
| Type     | 
| Property | 
| Property | 
| Property | 
| Property | 