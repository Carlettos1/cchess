# Ideas
Here is where i take notes on ideas and concepts either stablished or new.

# Pieces

## Classical
These are the classical chess pieces, they behave a bit different. Mainly the pawn always can move forward two tiles.

| id | Move ($\mathcal{M}$) | Take ($\mathcal{T}$) | Attack ($\mathcal{A}$) | Ability | Types |
| --- | --- | --- | --- | --- | --- |
| pawn | Forward(2) | ForwardDiagonal(0) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| knight | SymmetricalLeap([(1, 2)]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(3) |
| bishop | InfiniteRay([NE, SE, SW, NW]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(2) |
| rook | InfiniteRay([N, E, S, W]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| queen | InfiniteRay([N, NE, E, SE, S, SW, W, NW]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Hero |
| king | FullStep | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Hero, Immune |

## Starting
These are the starting pieces that the board starts with.

| id | Move ($\mathcal{M}$) | Take ($\mathcal{T}$) | Attack ($\mathcal{A}$) | Ability | Types |
| --- | --- | --- | --- | --- | --- |
| super_pawn | Forward(2) & ForwardDiagonal(1) | Forward(1) & ForwardDiagonal(0) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Immune, Trans(2) |
| crazy_pawn | RandomRay(2) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| shield_bearer |  Forward(2) | ForwardDiagonal(0) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(1) |
| builder | DiagonalLeap(2) | Step([NE, SE, SW, NW]) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(3) |
| wall | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\times$ | Struct, Imp(3) |
| cannon | Step([N, E, S, W]) | $\cancel{\ \mathcal{T}\ }$ | AreaSquare(5) | $\times$ | Struct |
| catapult | Step([N, E, S, W]) | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| ship | Ray(0-3, [N, NE, E, SE, S, SW, W, NW]) | FullStep | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| tesla_tower | Step([N, E, S, W]) | $\mathcal{T} = \mathcal{M}$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| archer | TaxicabRange(2) | $\cancel{\ \mathcal{T}\ }$ | TaxicabRange(6) | $\times$ | Bio, Trans(3) |
| ballista | Step([N, E, S, W]) | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| ram | Step([N, E, S, W]) | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Struct |
| warlock | Ray(0-2, [NE, SE, SW, NW]) | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Trans(5), Demonic, Immune |
| paladin | InfiniteRay([N, NE, E, SE, S, SW, W, NW]) | InfiniteRay([N, NE, E, SE, S, SW, W, NW]) | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(4), Hero, Immune |
| magician | Ray(0-2, [N, E, S, W]) | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio, Trans(4), Hero, Immune |

## Demonic
These are units summoned by the portal that the warlock creates.

| id | Move ($\mathcal{M}$) | Take ($\mathcal{T}$) | Attack ($\mathcal{A}$) | Ability | Types |
| --- | --- | --- | --- | --- | --- |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |
| name | $\cancel{\ \mathcal{M}\ }$ | $\cancel{\ \mathcal{T}\ }$ | $\cancel{\ \mathcal{A}\ }$ | $\checkmark$ | Bio |

# Impenetrable and Strength
This section is mainly for: Ram, Balista, Builder(Wall), ShieldBearer.

These two are opposites. The idea is that some attacks may needed to be blocked before it is stopped. The basic formula is:

`defense >= strength`

Here, defense is the impenetrable ammount (number in rust enum Type::Impenetrable(usize)), and strength is the strength ammount (number in rust enum Property::Strength(usize))

If it is true, the attack is stopped. In case of a Balista, the attack stops and doesn't do any more harm; in case of a Ram, the attack kills it defender and the ram.

So, there needs to be 4 things.

1. RayAttack
2. Condition for stopping 
3. List of after effects
3. 