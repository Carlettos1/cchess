# Ideas
Here is where i take notes on ideas and concepts either stablished or new.

# Impenetrable and Strength
This section is mainly for: Ram, Balista, Wall, ShieldBearer.

These two are opposites. The idea is that some attacks may needed to be blocked before it is stopped. The basic formula is:

`defense >= strength`

Here, defense is the impenetrable ammount (number in rust enum Type::Impenetrable(usize)), and strength is the strength ammount (number in rust enum Property::Strength(usize))

If it is true, the attack is stopped. In case of a Balista, the attack stops and doesn't do any more harm; in case of a Ram, the attack kills it defender and the ram.

So, there needs to be 4 things.

1. RayAttack
2. Condition for stopping 
3. 