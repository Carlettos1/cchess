use log::warn;
use serde::{Deserialize, Serialize};

use crate::{
    ability::{self, Ability},
    board::{Board, Mana},
    pattern::Pattern,
    Action, Color, Info, Pos, ReducedTime, Time,
};

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct PieceData {
    pub id: String,
    pub moved: bool,
    pub cooldown: Time,
    pub color: Color,
    pub types: Types,
    pub effects: Effects,
    pub properties: Properties,
}

impl PieceData {
    pub fn new(color: Color, types: Vec<Type>) -> Self {
        Self {
            color,
            types: Types(types),
            ..Default::default()
        }
    }

    pub fn with_props(color: Color, types: Vec<Type>, properties: Vec<Property>) -> Self {
        Self {
            color,
            types: Types(types),
            properties: Properties(properties),
            ..Default::default()
        }
    }

    pub fn can_do(&self, action: &Action) -> bool {
        self.types.can_do(action) && self.effects.can_do(action)
    }

    pub fn on_do(&self, action: &Action) {
        self.types.on_do(action);
        self.effects.on_do(action);
    }

    pub fn can_be(&self, action: &Action) -> bool {
        self.types.can_be(action) && self.effects.can_be(action)
    }

    pub fn on_be(&self, action: &Action) {
        self.types.on_be(action);
        self.effects.on_be(action);
    }

    pub fn get_strength(&self) -> usize {
        self.properties.strength()
    }

    pub fn add_effect(&mut self, effect: Effect) {
        self.effects.0.push(effect)
    }

    pub fn has_effect(&self, effect: &Effect) -> bool {
        self.effects.0.contains(effect)
    }

    /// Tick this PieceData, the time param should be ONLY a round, turn or movement. This method doesn't handle mixes of times.
    pub fn tick(&mut self, time: &Time) {
        self.effects.pre_tick(time);
        if time.is_movement() {
            self.cooldown.on_movement();
        } else if time.is_turn() {
            self.moved = false;
            self.cooldown.on_turn();
        } else if time.is_round() {
            self.cooldown.on_round();
        }
        self.effects.post_tick(time);
    }
}

/// Immutable definition of a piece.
///
/// Pieces should be instanced based on a piece definition + color.
/// After that, pieces can be changed however they want in the middle of the game.
#[derive(Debug, Default, Deserialize, Serialize, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct PieceDefinition {
    #[serde(default = "generate_random_id")]
    pub id: String,
    pub types: Types,
    pub properties: Properties,
    pub move_action: Option<PatternActionDefinition>,
    pub take_action: Option<PatternActionDefinition>,
    pub attack_action: Option<PatternActionDefinition>,
    pub ability_action: Option<AbilityActionDefinition>,
}

impl PieceDefinition {
    /// Parse a definition, rejecting misspelled fields.
    pub fn from_ron(source: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(source)
    }

    pub fn data(&self, color: Color) -> PieceData {
        PieceData {
            color,
            id: self.id.clone(),
            types: self.types.clone(),
            properties: self.properties.clone(),
            ..Default::default()
        }
    }
}

/// Built-in definitions are embedded at compile time and parsed once.
pub fn definitions() -> &'static [PieceDefinition] {
    static DEFINITIONS: std::sync::OnceLock<Vec<PieceDefinition>> = std::sync::OnceLock::new();
    DEFINITIONS.get_or_init(|| {
        [
            ("pawn", include_str!("../assets/pieces/pawn.ron")),
            ("knight", include_str!("../assets/pieces/knight.ron")),
            ("bishop", include_str!("../assets/pieces/bishop.ron")),
            ("rook", include_str!("../assets/pieces/rook.ron")),
            ("queen", include_str!("../assets/pieces/queen.ron")),
            ("king", include_str!("../assets/pieces/king.ron")),
            ("archer", include_str!("../assets/pieces/archer.ron")),
            ("ballista", include_str!("../assets/pieces/ballista.ron")),
            ("builder", include_str!("../assets/pieces/builder.ron")),
            ("cannon", include_str!("../assets/pieces/cannon.ron")),
            ("catapult", include_str!("../assets/pieces/catapult.ron")),
            (
                "crazy_pawn",
                include_str!("../assets/pieces/crazy_pawn.ron"),
            ),
            ("magician", include_str!("../assets/pieces/magician.ron")),
            ("paladin", include_str!("../assets/pieces/paladin.ron")),
            ("ram", include_str!("../assets/pieces/ram.ron")),
            (
                "shield_bearer",
                include_str!("../assets/pieces/shield_bearer.ron"),
            ),
            ("ship", include_str!("../assets/pieces/ship.ron")),
            (
                "super_pawn",
                include_str!("../assets/pieces/super_pawn.ron"),
            ),
            (
                "tesla_tower",
                include_str!("../assets/pieces/tesla_tower.ron"),
            ),
            ("wall", include_str!("../assets/pieces/wall.ron")),
            ("warlock", include_str!("../assets/pieces/warlock.ron")),
            ("portal", include_str!("../assets/pieces/portal.ron")),
        ]
        .into_iter()
        .map(|(id, source)| {
            let definition = PieceDefinition::from_ron(source)
                .unwrap_or_else(|error| panic!("Invalid piece asset {id}: {error}"));
            assert_eq!(definition.id, id, "Piece asset ID must match its filename");
            definition
        })
        .collect()
    })
}

pub fn generate_random_id() -> String {
    let random: String = format!("{}", rand::random::<u128>());
    warn!(
        "Piece didn't have an assigned id, randomly generating: {}",
        random
    );
    random
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub enum Piece {
    #[default]
    None,

    // Default pieces
    Pawn(PieceData),
    Knight(PieceData),
    Bishop(PieceData),
    Rook(PieceData),
    Queen(PieceData),
    King(PieceData),

    // Custom starting pieces
    Archer(PieceData),
    Ballista(PieceData),
    Builder(PieceData),
    Cannon(PieceData),
    Catapult(PieceData),
    CrazyPawn(PieceData),
    Magician(PieceData),
    Paladin(PieceData),
    Ram(PieceData),
    ShieldBearer(PieceData),
    Ship(PieceData),
    SuperPawn(PieceData),
    TeslaTower(PieceData),
    Wall(PieceData),
    Warlock(PieceData),

    // Demonic pieces
    Portal(PieceData),
    // TODO: golem and necromancer images
}

impl Piece {
    pub fn color(&self) -> Option<&Color> {
        match self {
            Piece::None => None,
            Piece::Pawn(data) => Some(&data.color),
            Piece::Knight(data) => Some(&data.color),
            Piece::Bishop(data) => Some(&data.color),
            Piece::Rook(data) => Some(&data.color),
            Piece::Queen(data) => Some(&data.color),
            Piece::King(data) => Some(&data.color),
            Piece::Archer(data) => Some(&data.color),
            Piece::Ballista(data) => Some(&data.color),
            Piece::Builder(data) => Some(&data.color),
            Piece::Cannon(data) => Some(&data.color),
            Piece::Catapult(data) => Some(&data.color),
            Piece::CrazyPawn(data) => Some(&data.color),
            Piece::Magician(data) => Some(&data.color),
            Piece::Paladin(data) => Some(&data.color),
            Piece::Ram(data) => Some(&data.color),
            Piece::ShieldBearer(data) => Some(&data.color),
            Piece::Ship(data) => Some(&data.color),
            Piece::SuperPawn(data) => Some(&data.color),
            Piece::TeslaTower(data) => Some(&data.color),
            Piece::Wall(data) => Some(&data.color),
            Piece::Warlock(data) => Some(&data.color),
            Piece::Portal(data) => Some(&data.color),
        }
    }

    pub fn data(&self) -> Option<&PieceData> {
        match self {
            Piece::None => None,
            Piece::Pawn(data) => Some(data),
            Piece::Knight(data) => Some(data),
            Piece::Bishop(data) => Some(data),
            Piece::Rook(data) => Some(data),
            Piece::Queen(data) => Some(data),
            Piece::King(data) => Some(data),
            Piece::Archer(data) => Some(data),
            Piece::Ballista(data) => Some(data),
            Piece::Builder(data) => Some(data),
            Piece::Cannon(data) => Some(data),
            Piece::Catapult(data) => Some(data),
            Piece::CrazyPawn(data) => Some(data),
            Piece::Magician(data) => Some(data),
            Piece::Paladin(data) => Some(data),
            Piece::Ram(data) => Some(data),
            Piece::ShieldBearer(data) => Some(data),
            Piece::Ship(data) => Some(data),
            Piece::SuperPawn(data) => Some(data),
            Piece::TeslaTower(data) => Some(data),
            Piece::Wall(data) => Some(data),
            Piece::Warlock(data) => Some(data),
            Piece::Portal(data) => Some(data),
        }
    }

    pub fn mut_data(&mut self) -> Option<&mut PieceData> {
        match self {
            Piece::None => None,
            Piece::Pawn(data) => Some(data),
            Piece::Knight(data) => Some(data),
            Piece::Bishop(data) => Some(data),
            Piece::Rook(data) => Some(data),
            Piece::Queen(data) => Some(data),
            Piece::King(data) => Some(data),
            Piece::Archer(data) => Some(data),
            Piece::Ballista(data) => Some(data),
            Piece::Builder(data) => Some(data),
            Piece::Cannon(data) => Some(data),
            Piece::Catapult(data) => Some(data),
            Piece::CrazyPawn(data) => Some(data),
            Piece::Magician(data) => Some(data),
            Piece::Paladin(data) => Some(data),
            Piece::Ram(data) => Some(data),
            Piece::ShieldBearer(data) => Some(data),
            Piece::Ship(data) => Some(data),
            Piece::SuperPawn(data) => Some(data),
            Piece::TeslaTower(data) => Some(data),
            Piece::Wall(data) => Some(data),
            Piece::Warlock(data) => Some(data),
            Piece::Portal(data) => Some(data),
        }
    }

    pub fn tick(&mut self, time: &Time) {
        if let Some(data) = self.mut_data() {
            data.tick(time);
        }
    }

    pub fn add_type(&mut self, type_: Type) {
        if let Some(data) = self.mut_data() {
            data.types.0.push(type_);
        }
    }

    pub fn is_type(&self, type_: &Type) -> bool {
        match type_ {
            Type::Biologic => self.is_biologic(),
            Type::Dead => self.is_dead(),
            Type::Demonic => self.is_demonic(),
            Type::Heroic => self.is_heroic(),
            Type::Immune => self.is_immune(),
            Type::Impenetrable(s) => self.is_impenetrable(s),
            Type::Structure => self.is_structure(),
            Type::Tough(s) => self.is_tough(s),
            Type::Transportable(w) => self.is_transportable(w),
        }
    }

    pub fn is_biologic(&self) -> bool {
        match self.data() {
            None => false,
            Some(data) => data.types.0.iter().any(|t| matches!(t, Type::Biologic)),
        }
    }

    pub fn is_structure(&self) -> bool {
        match self.data() {
            None => false,
            Some(data) => data.types.0.iter().any(|t| matches!(t, Type::Structure)),
        }
    }

    pub fn is_transportable(&self, max_weight: &usize) -> bool {
        match self.data() {
            None => false,
            Some(data) => data
                .types
                .0
                .iter()
                .any(|t| matches!(t, Type::Transportable(weight) if weight <= max_weight)),
        }
    }

    pub fn is_impenetrable(&self, min_strength: &usize) -> bool {
        match self.data() {
            None => false,
            Some(data) => data
                .types
                .0
                .iter()
                .any(|t| matches!(t, Type::Impenetrable(strength) if strength >= min_strength)),
        }
    }

    pub fn is_immune(&self) -> bool {
        match self.data() {
            None => false,
            Some(data) => data.types.0.iter().any(|t| matches!(t, Type::Immune)),
        }
    }

    pub fn is_heroic(&self) -> bool {
        match self.data() {
            None => false,
            Some(data) => data.types.0.iter().any(|t| matches!(t, Type::Heroic)),
        }
    }

    pub fn is_demonic(&self) -> bool {
        match self.data() {
            None => false,
            Some(data) => data.types.0.iter().any(|t| matches!(t, Type::Demonic)),
        }
    }

    // CHECK: is this the correct way to implement toughness?
    pub fn is_tough(&self, max_life: &usize) -> bool {
        match self.data() {
            None => false,
            Some(data) => data
                .types
                .0
                .iter()
                .any(|t| matches!(t, Type::Tough(life) if life <= max_life)),
        }
    }

    pub fn is_dead(&self) -> bool {
        match self.data() {
            None => false,
            Some(data) => data.types.0.iter().any(|t| matches!(t, Type::Dead)),
        }
    }

    pub fn definition(&self) -> Option<&'static PieceDefinition> {
        let id = match self {
            Self::None => return None,
            Self::Pawn(_) => "pawn",
            Self::Knight(_) => "knight",
            Self::Bishop(_) => "bishop",
            Self::Rook(_) => "rook",
            Self::Queen(_) => "queen",
            Self::King(_) => "king",
            Self::Archer(_) => "archer",
            Self::Ballista(_) => "ballista",
            Self::Builder(_) => "builder",
            Self::Cannon(_) => "cannon",
            Self::Catapult(_) => "catapult",
            Self::CrazyPawn(_) => "crazy_pawn",
            Self::Magician(_) => "magician",
            Self::Paladin(_) => "paladin",
            Self::Ram(_) => "ram",
            Self::ShieldBearer(_) => "shield_bearer",
            Self::Ship(_) => "ship",
            Self::SuperPawn(_) => "super_pawn",
            Self::TeslaTower(_) => "tesla_tower",
            Self::Wall(_) => "wall",
            Self::Warlock(_) => "warlock",
            Self::Portal(_) => "portal",
        };
        definitions().iter().find(|definition| definition.id == id)
    }

    pub fn can_do(&self, board: &Board, action: Action) -> bool {
        let (Some(data), Some(definition)) = (self.data(), self.definition()) else {
            return false;
        };
        if !data.can_do(&action) {
            return false;
        }
        let (pattern, from, to) = match &action {
            Action::Move { from, to } => (&definition.move_action, from, to),
            Action::Take { from, to } => (&definition.take_action, from, to),
            Action::Attack { from, to } => (&definition.attack_action, from, to),
            Action::Ability { from, info } => {
                return definition.ability_action.as_ref().is_some_and(|ability| {
                    ability
                        .conditions
                        .iter()
                        .all(|condition| condition.matches(board, from, info))
                        && ability
                            .effects
                            .iter()
                            .all(|effect| effect.can_use(board, from, info))
                })
            }
        };
        pattern
            .as_ref()
            .is_some_and(|action| action.pattern.matches(board, data, from, to))
    }

    pub fn ability(board: &mut Board, from: Pos, info: Info) {
        let piece = board.get(&from).unwrap().piece.clone();
        if let Some(ability) = piece
            .definition()
            .and_then(|definition| definition.ability_action.as_ref())
        {
            for effect in &ability.effects {
                effect.apply(board, &from, info.clone());
            }
            if let Some(data) = piece.data() {
                data.on_do(&Action::Ability { from, info });
            }
        }
    }

    pub fn pawn(color: Color) -> Self {
        Self::Pawn(
            definitions()
                .iter()
                .find(|definition| definition.id == "pawn")
                .unwrap()
                .data(color),
        )
    }

    pub fn knight(color: Color) -> Self {
        Self::Knight(
            definitions()
                .iter()
                .find(|definition| definition.id == "knight")
                .unwrap()
                .data(color),
        )
    }

    pub fn bishop(color: Color) -> Self {
        Self::Bishop(
            definitions()
                .iter()
                .find(|definition| definition.id == "bishop")
                .unwrap()
                .data(color),
        )
    }

    pub fn rook(color: Color) -> Self {
        Self::Rook(
            definitions()
                .iter()
                .find(|definition| definition.id == "rook")
                .unwrap()
                .data(color),
        )
    }

    pub fn queen(color: Color) -> Self {
        Self::Queen(
            definitions()
                .iter()
                .find(|definition| definition.id == "queen")
                .unwrap()
                .data(color),
        )
    }

    pub fn king(color: Color) -> Self {
        Self::King(
            definitions()
                .iter()
                .find(|definition| definition.id == "king")
                .unwrap()
                .data(color),
        )
    }

    pub fn archer(color: Color) -> Self {
        Self::Archer(
            definitions()
                .iter()
                .find(|definition| definition.id == "archer")
                .unwrap()
                .data(color),
        )
    }

    pub fn ballista(color: Color) -> Self {
        Self::Ballista(
            definitions()
                .iter()
                .find(|definition| definition.id == "ballista")
                .unwrap()
                .data(color),
        )
    }

    pub fn builder(color: Color) -> Self {
        Self::Builder(
            definitions()
                .iter()
                .find(|definition| definition.id == "builder")
                .unwrap()
                .data(color),
        )
    }

    pub fn cannon(color: Color) -> Self {
        Self::Cannon(
            definitions()
                .iter()
                .find(|definition| definition.id == "cannon")
                .unwrap()
                .data(color),
        )
    }

    pub fn catapult(color: Color) -> Self {
        Self::Catapult(
            definitions()
                .iter()
                .find(|definition| definition.id == "catapult")
                .unwrap()
                .data(color),
        )
    }

    pub fn crazy_pawn(color: Color) -> Self {
        Self::CrazyPawn(
            definitions()
                .iter()
                .find(|definition| definition.id == "crazy_pawn")
                .unwrap()
                .data(color),
        )
    }

    pub fn magician(color: Color) -> Self {
        Self::Magician(
            definitions()
                .iter()
                .find(|definition| definition.id == "magician")
                .unwrap()
                .data(color),
        )
    }

    pub fn paladin(color: Color) -> Self {
        Self::Paladin(
            definitions()
                .iter()
                .find(|definition| definition.id == "paladin")
                .unwrap()
                .data(color),
        )
    }

    pub fn ram(color: Color) -> Self {
        Self::Ram(
            definitions()
                .iter()
                .find(|definition| definition.id == "ram")
                .unwrap()
                .data(color),
        )
    }

    pub fn shield_bearer(color: Color) -> Self {
        Self::ShieldBearer(
            definitions()
                .iter()
                .find(|definition| definition.id == "shield_bearer")
                .unwrap()
                .data(color),
        )
    }

    pub fn ship(color: Color) -> Self {
        Self::Ship(
            definitions()
                .iter()
                .find(|definition| definition.id == "ship")
                .unwrap()
                .data(color),
        )
    }

    pub fn super_pawn(color: Color) -> Self {
        Self::SuperPawn(
            definitions()
                .iter()
                .find(|definition| definition.id == "super_pawn")
                .unwrap()
                .data(color),
        )
    }

    pub fn tesla_tower(color: Color) -> Self {
        Self::TeslaTower(
            definitions()
                .iter()
                .find(|definition| definition.id == "tesla_tower")
                .unwrap()
                .data(color),
        )
    }

    pub fn wall(color: Color) -> Self {
        Self::Wall(
            definitions()
                .iter()
                .find(|definition| definition.id == "wall")
                .unwrap()
                .data(color),
        )
    }

    pub fn warlock(color: Color) -> Self {
        Self::Warlock(
            definitions()
                .iter()
                .find(|definition| definition.id == "warlock")
                .unwrap()
                .data(color),
        )
    }

    pub fn portal(color: Color) -> Self {
        Self::Portal(
            definitions()
                .iter()
                .find(|definition| definition.id == "portal")
                .unwrap()
                .data(color),
        )
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub enum Type {
    Biologic,
    Structure,
    /// This piece can be transported, it has a weight
    Transportable(usize),
    /// Abilities cannot go through this piece, it has a strength
    Impenetrable(usize),
    /// Immune from habilities
    Immune,
    /// Immune from attacks
    Heroic,
    /// They give back mana when killed
    Demonic,
    /// They need to be killed multiple times, works like health
    Tough(usize),
    /// Dead pieces are in control of a necromancer
    Dead,
}

impl Type {
    pub fn can_do(&self, _action: &Action) -> bool {
        match self {
            Type::Biologic => true,
            Type::Structure => true,
            Type::Transportable(_) => true,
            Type::Impenetrable(_) => true,
            Type::Immune => true,
            Type::Heroic => true,
            Type::Demonic => true,
            Type::Tough(_) => true,
            Type::Dead => true,
        }
    }

    pub fn on_do(&self, _action: &Action) {
        match self {
            Type::Biologic => (),
            Type::Structure => (),
            Type::Transportable(_) => (),
            Type::Impenetrable(_) => (),
            Type::Immune => (),
            Type::Heroic => (),
            Type::Demonic => (),
            Type::Tough(_) => (),
            Type::Dead => (),
        }
    }

    pub fn can_be(&self, action: &Action) -> bool {
        match self {
            Type::Biologic => true,
            Type::Structure => true,
            Type::Transportable(_) => true,
            Type::Impenetrable(_) => true,
            Type::Immune if action.is_ability() => false,
            Type::Immune => true,
            Type::Heroic if action.is_attack() => false,
            Type::Heroic => true,
            Type::Demonic => true,
            Type::Tough(_) => true,
            Type::Dead => true,
        }
    }

    pub fn on_be(&self, _action: &Action) {
        match self {
            Type::Biologic => (),
            Type::Structure => (),
            Type::Transportable(_) => (),
            Type::Impenetrable(_) => (),
            Type::Immune => (),
            Type::Heroic => (),
            Type::Demonic => todo!("Add mana to player on dead"),
            Type::Tough(_) => todo!("implement toughness"),
            Type::Dead => (),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub enum Effect {
    Deactivate(Time),
    Fire(Time),
    Ice(Time),
    Invulnerability(Time),
}

impl Effect {
    pub fn deactivate() -> Self {
        Effect::Deactivate(Time::rounds(6))
    }

    pub fn fire() -> Self {
        Effect::Fire(Time::rounds(5))
    }

    pub fn ice() -> Self {
        Effect::Ice(Time::rounds(3))
    }

    pub fn invulnerability() -> Self {
        Effect::Invulnerability(Time::rounds(3))
    }

    pub fn can_do(&self, _action: &Action) -> bool {
        match self {
            Effect::Deactivate(_) => false,
            Effect::Fire(_) => true,
            Effect::Ice(_) => false,
            Effect::Invulnerability(_) => true,
        }
    }

    pub fn on_do(&self, _action: &Action) {
        match self {
            Effect::Deactivate(_) => (),
            Effect::Fire(_) => (),
            Effect::Ice(_) => (),
            Effect::Invulnerability(_) => (),
        }
    }

    pub fn can_be(&self, _action: &Action) -> bool {
        match self {
            Effect::Deactivate(_) => true,
            Effect::Fire(_) => true,
            Effect::Ice(_) => true,
            Effect::Invulnerability(_) => false,
        }
    }

    pub fn on_be(&self, _action: &Action) {
        match self {
            Effect::Deactivate(_) => (),
            Effect::Fire(_) => (),
            Effect::Ice(_) => (),
            Effect::Invulnerability(_) => (),
        }
    }

    pub fn pre_tick(&mut self, time: &Time) {
        let cd = match self {
            Effect::Deactivate(time) => time,
            Effect::Fire(time) => time,
            Effect::Ice(time) => time,
            Effect::Invulnerability(time) => time,
        };

        if time.is_movement() {
            cd.on_movement();
        } else if time.is_turn() {
            cd.on_turn();
        } else if time.is_round() {
            cd.on_round();
        }
    }

    pub fn post_tick(&mut self, _time: &Time) {
        match self {
            Effect::Deactivate(_) => (),
            Effect::Fire(_time) => {
                // TODO: this should kill the piece
            }
            Effect::Ice(_) => (),
            Effect::Invulnerability(_) => (),
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub enum Property {
    #[default]
    None,
    // This property is for pieces that can only use one time its ability, like the king.
    AbilityUsed(bool),
    // This property is for pieces that have been taken multiple times. Needed to use Type::Tough.
    Taken(usize),
    // This property is for pieces that have multiple pieces, like the necromancer.
    Pieces(Vec<Piece>),
    // This property is for pieces that have a strength, like the ballista. Needed for pieces that interact with Type::Impenetrable.
    Strength(usize),
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Types(pub Vec<Type>);

impl Types {
    pub fn can_do(&self, action: &Action) -> bool {
        self.0.iter().all(|t| t.can_do(action))
    }

    pub fn on_do(&self, action: &Action) {
        self.0.iter().for_each(|t| t.on_do(action))
    }

    pub fn can_be(&self, action: &Action) -> bool {
        self.0.iter().all(|t| t.can_be(action))
    }

    pub fn on_be(&self, action: &Action) {
        self.0.iter().for_each(|t| t.on_do(action))
    }
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Effects(pub Vec<Effect>);

impl Effects {
    pub fn can_do(&self, action: &Action) -> bool {
        self.0.iter().all(|e| e.can_do(action))
    }

    pub fn on_do(&self, action: &Action) {
        self.0.iter().for_each(|e| e.on_do(action))
    }

    pub fn can_be(&self, action: &Action) -> bool {
        self.0.iter().all(|e| e.can_be(action))
    }

    pub fn on_be(&self, action: &Action) {
        self.0.iter().for_each(|e| e.on_do(action))
    }

    pub fn pre_tick(&mut self, time: &Time) {
        self.0.iter_mut().for_each(|e| e.pre_tick(time))
    }

    pub fn post_tick(&mut self, time: &Time) {
        self.0.iter_mut().for_each(|e| e.post_tick(time))
    }
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct Properties(pub Vec<Property>);

impl Properties {
    pub fn has_used_ability(&self) -> bool {
        self.0
            .iter()
            .any(|p| matches!(p, Property::AbilityUsed(true)))
    }

    // CHECK: optimal way to implement this, avoiding filter_map and using find?
    pub fn taken_times(&self) -> usize {
        self.0
            .iter()
            .filter_map(|p| match p {
                Property::Taken(times) => Some(*times),
                _ => None,
            })
            .sum()
    }

    pub fn contains_pawn(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Pawn(_)))))
    }

    pub fn contains_knight(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Knight(_)))))
    }

    pub fn contains_bishop(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Bishop(_)))))
    }

    pub fn contains_rook(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Rook(_)))))
    }

    pub fn contains_queen(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Queen(_)))))
    }

    pub fn contains_king(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::King(_)))))
    }

    pub fn contains_archer(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Archer(_)))))
    }

    pub fn contains_ballista(&self) -> bool {
        self.0.iter().any(|p| matches!(p, Property::Pieces(pieces) if pieces.iter().any(|p| matches!(p, Piece::Ballista(_)))))
    }

    pub fn strength(&self) -> usize {
        self.0
            .iter()
            .filter_map(|p| match p {
                Property::Strength(strength) => Some(*strength),
                _ => None,
            })
            .sum()
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct PatternActionDefinition {
    pub pattern: Pattern,
}

#[derive(Debug, Default, Deserialize, Serialize, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct AbilityActionDefinition {
    pub pattern: Option<Pattern>,
    pub mana_cost: Mana,
    pub cooldown: ReducedTime,
    pub conditions: Vec<ActionCondition>,
    pub effects: Vec<ActionEffect>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum ActionCondition {
    OnBoardEnd,
    DestinationEmpty,
    TargetEnemy,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum ActionEffect {
    MoveActorToTarget,
    RemoveTarget,
    RookAbility,
    Promotion,
    BishopAbility,
    KnightAbility,
    BuilderAbility,
    CatapultAbility,
    CrazyPawnAbility,
    MagicianAbility,
    PaladinAbility,
    RamAbility,
    ShieldBearerAbility,
    ShipAbility,
    SuperPawnAbility,
    TeslaTowerAbility,
    WarlockAbility,
    PortalAbility,
    QueenAbility,
    Teleport { pattern: Pattern },
    Move { pattern: Pattern },
}

impl ActionCondition {
    fn matches(&self, board: &Board, from: &Pos, info: &Info) -> bool {
        match self {
            Self::OnBoardEnd => ability::Pawn::can_use(board, from, info),
            Self::DestinationEmpty => matches!(info, Info::Pos(to) if board.is_empty(to)),
            Self::TargetEnemy => {
                matches!(info, Info::Pos(to) if board.has_piece(to) && !board.same_color(from, to))
            }
        }
    }
}

impl ActionEffect {
    fn can_use(&self, board: &Board, from: &Pos, info: &Info) -> bool {
        match self {
            Self::Promotion => ability::Pawn::can_use(board, from, info),
            Self::KnightAbility => ability::Knight::can_use(board, from, info),
            Self::BishopAbility => ability::Bishop::can_use(board, from, info),
            Self::RookAbility => ability::Rook::can_use(board, from, info),
            Self::BuilderAbility => ability::Builder::can_use(board, from, info),
            Self::CatapultAbility => ability::Catapult::can_use(board, from, info),
            Self::CrazyPawnAbility => ability::CrazyPawn::can_use(board, from, info),
            Self::MagicianAbility => ability::Magician::can_use(board, from, info),
            Self::PaladinAbility => ability::Paladin::can_use(board, from, info),
            Self::RamAbility => ability::Ram::can_use(board, from, info),
            Self::ShieldBearerAbility => ability::ShieldBearer::can_use(board, from, info),
            Self::ShipAbility => ability::Ship::can_use(board, from, info),
            Self::SuperPawnAbility => ability::SuperPawn::can_use(board, from, info),
            Self::TeslaTowerAbility => ability::TeslaTower::can_use(board, from, info),
            Self::WarlockAbility => ability::Warlock::can_use(board, from, info),
            Self::PortalAbility => ability::Portal::can_use(board, from, info),
            Self::QueenAbility => ability::Queen::can_use(board, from, info),
            Self::Teleport { pattern } | Self::Move { pattern } => matches!(info, Info::Pos(to)
                if board.is_empty(to) && board.get_data(from).is_some_and(|data| pattern.matches(board, data, from, to))),
            Self::MoveActorToTarget => matches!(info, Info::Pos(to) if board.is_empty(to)),
            Self::RemoveTarget => matches!(info, Info::Pos(to) if board.has_piece(to)),
        }
    }

    fn apply(&self, board: &mut Board, from: &Pos, info: Info) {
        match self {
            Self::Promotion => ability::Pawn::r#use(board, from, info),
            Self::KnightAbility => ability::Knight::r#use(board, from, info),
            Self::BishopAbility => ability::Bishop::r#use(board, from, info),
            Self::RookAbility => ability::Rook::r#use(board, from, info),
            Self::BuilderAbility => ability::Builder::r#use(board, from, info),
            Self::CatapultAbility => ability::Catapult::r#use(board, from, info),
            Self::CrazyPawnAbility => ability::CrazyPawn::r#use(board, from, info),
            Self::MagicianAbility => ability::Magician::r#use(board, from, info),
            Self::PaladinAbility => ability::Paladin::r#use(board, from, info),
            Self::RamAbility => ability::Ram::r#use(board, from, info),
            Self::ShieldBearerAbility => ability::ShieldBearer::r#use(board, from, info),
            Self::ShipAbility => ability::Ship::r#use(board, from, info),
            Self::SuperPawnAbility => ability::SuperPawn::r#use(board, from, info),
            Self::TeslaTowerAbility => ability::TeslaTower::r#use(board, from, info),
            Self::WarlockAbility => ability::Warlock::r#use(board, from, info),
            Self::PortalAbility => ability::Portal::r#use(board, from, info),
            Self::QueenAbility => ability::Queen::r#use(board, from, info),
            Self::Teleport { .. } | Self::Move { .. } | Self::MoveActorToTarget => {
                if let Info::Pos(to) = info {
                    board.move_piece(from, &to);
                }
            }
            Self::RemoveTarget => {
                if let Info::Pos(to) = info {
                    board.attack_piece(from, &to);
                }
            }
        }
    }
}

#[cfg(test)]
mod migration_tests {
    use super::*;
    use crate::pattern;
    impl Piece {
        fn legacy_can_do(&self, board: &Board, action: Action) -> bool {
            match self.data() {
                None => false,
                Some(data) => {
                    data.can_do(&action)
                        && match (self, action) {
                            (Piece::None, _) => false,
                            (Piece::Pawn(data), Action::Move { from, to }) => {
                                pattern::pawn_move(board, &data.color, &from, &to)
                            }
                            (Piece::Pawn(data), Action::Take { from, to }) => {
                                pattern::pawn_take(board, &data.color, &from, &to)
                            }
                            (Piece::Pawn(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Pawn(_), Action::Ability { from, info }) => {
                                ability::Pawn::can_use(board, &from, &info)
                            }
                            (Piece::Knight(_), Action::Move { from, to }) => {
                                pattern::knight(&from, &to)
                            }
                            (Piece::Knight(_), Action::Take { from, to }) => {
                                pattern::knight(&from, &to)
                            }
                            (Piece::Knight(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Knight(_), Action::Ability { from, info }) => {
                                ability::Knight::can_use(board, &from, &info)
                            }
                            (Piece::Bishop(_), Action::Move { from, to }) => {
                                pattern::bishop(board, &from, &to)
                            }
                            (Piece::Bishop(_), Action::Take { from, to }) => {
                                pattern::bishop(board, &from, &to)
                            }
                            (Piece::Bishop(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Bishop(_), Action::Ability { from, info }) => {
                                ability::Bishop::can_use(board, &from, &info)
                            }
                            (Piece::Rook(_), Action::Move { from, to }) => {
                                pattern::rook(board, &from, &to)
                            }
                            (Piece::Rook(_), Action::Take { from, to }) => {
                                pattern::rook(board, &from, &to)
                            }
                            (Piece::Rook(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Rook(_), Action::Ability { from, info }) => {
                                ability::Rook::can_use(board, &from, &info)
                            }
                            (Piece::Queen(_), Action::Move { from, to }) => {
                                pattern::queen(board, &from, &to)
                            }
                            (Piece::Queen(_), Action::Take { from, to }) => {
                                pattern::queen(board, &from, &to)
                            }
                            (Piece::Queen(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Queen(_), Action::Ability { from, info }) => {
                                ability::Queen::can_use(board, &from, &info)
                            }
                            (Piece::King(_), Action::Move { from, to }) => {
                                pattern::king(&from, &to)
                            }
                            (Piece::King(_), Action::Take { from, to }) => {
                                pattern::king(&from, &to)
                            }
                            (Piece::King(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::King(_), Action::Ability { from, info }) => {
                                ability::King::can_use(board, &from, &info)
                            }
                            (Piece::Archer(_), Action::Move { from, to }) => {
                                pattern::archer_move(&from, &to)
                            }
                            (Piece::Archer(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Archer(_), Action::Attack { from, to }) => {
                                pattern::square(&from, &to, 4)
                            }
                            (Piece::Archer(_), Action::Ability { from: _, info: _ }) => false,
                            (Piece::Ballista(_), Action::Move { from, to }) => {
                                pattern::structure_move(&from, &to)
                            }
                            (Piece::Ballista(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Ballista(data), Action::Attack { from, to }) => {
                                pattern::blockeable_cross(
                                    board,
                                    &from,
                                    &to,
                                    &data.color,
                                    6,
                                    data.get_strength(),
                                )
                            }
                            (Piece::Ballista(_), Action::Ability { from: _, info: _ }) => false,
                            (Piece::Builder(_), Action::Move { from, to }) => {
                                pattern::magician_move(&from, &to)
                            }
                            (Piece::Builder(_), Action::Take { from, to }) => {
                                pattern::cross(&from, &to, 1)
                            }
                            (Piece::Builder(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Builder(_), Action::Ability { from, info }) => {
                                ability::Builder::can_use(board, &from, &info)
                            }
                            (Piece::Cannon(_), Action::Move { from, to }) => {
                                pattern::structure_move(&from, &to)
                            }
                            (Piece::Cannon(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Cannon(_), Action::Attack { from, to }) => {
                                pattern::square(&from, &to, 3)
                            }
                            (Piece::Cannon(_), Action::Ability { from: _, info: _ }) => false,
                            (Piece::Catapult(_), Action::Move { from, to }) => {
                                pattern::structure_move(&from, &to)
                            }
                            (Piece::Catapult(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Catapult(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Catapult(_), Action::Ability { from, info }) => {
                                ability::Catapult::can_use(board, &from, &info)
                            }
                            (Piece::CrazyPawn(_), Action::Move { from, to }) => {
                                pattern::crazy_pawn(board, &from, &to)
                            }
                            (Piece::CrazyPawn(_), Action::Take { from, to }) => {
                                pattern::crazy_pawn(board, &from, &to)
                            }
                            (Piece::CrazyPawn(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::CrazyPawn(_), Action::Ability { from, info }) => {
                                ability::CrazyPawn::can_use(board, &from, &info)
                            }
                            (Piece::Magician(_), Action::Move { from, to }) => {
                                pattern::magician_move(&from, &to)
                            }
                            (Piece::Magician(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Magician(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Magician(_), Action::Ability { from, info }) => {
                                ability::Magician::can_use(board, &from, &info)
                            }
                            (Piece::Paladin(_), Action::Move { from, to }) => {
                                pattern::queen(board, &from, &to)
                            }
                            (Piece::Paladin(_), Action::Take { from, to }) => {
                                pattern::queen(board, &from, &to)
                            }
                            (Piece::Paladin(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Paladin(_), Action::Ability { from, info }) => {
                                ability::Paladin::can_use(board, &from, &info)
                            }
                            (Piece::Ram(_), Action::Move { from, to }) => {
                                pattern::structure_move(&from, &to)
                            }
                            (Piece::Ram(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Ram(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Ram(_), Action::Ability { from, info }) => {
                                ability::Ram::can_use(board, &from, &info)
                            }
                            (Piece::ShieldBearer(data), Action::Move { from, to }) => {
                                pattern::pawn_move(board, &data.color, &from, &to)
                            }
                            (Piece::ShieldBearer(data), Action::Take { from, to }) => {
                                pattern::pawn_take(board, &data.color, &from, &to)
                            }
                            (Piece::ShieldBearer(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::ShieldBearer(_), Action::Ability { from, info }) => {
                                ability::ShieldBearer::can_use(board, &from, &info)
                            }
                            (Piece::Ship(_), Action::Move { from, to }) => {
                                pattern::magician_move(&from, &to)
                            }
                            (Piece::Ship(_), Action::Take { from, to }) => {
                                pattern::king(&from, &to)
                            }
                            (Piece::Ship(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Ship(_), Action::Ability { from, info }) => {
                                ability::Ship::can_use(board, &from, &info)
                            }
                            (Piece::SuperPawn(_), Action::Move { from, to }) => {
                                pattern::super_pawn_move(board, &data.color, &from, &to)
                            }
                            (Piece::SuperPawn(_), Action::Take { from, to }) => {
                                pattern::super_pawn_take(board, &data.color, &from, &to)
                            }
                            (Piece::SuperPawn(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::SuperPawn(_), Action::Ability { from, info }) => {
                                ability::SuperPawn::can_use(board, &from, &info)
                            }
                            (Piece::TeslaTower(_), Action::Move { from, to }) => {
                                pattern::structure_move(&from, &to)
                            }
                            (Piece::TeslaTower(_), Action::Take { from, to }) => {
                                pattern::structure_move(&from, &to)
                            }
                            (Piece::TeslaTower(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::TeslaTower(_), Action::Ability { from, info }) => {
                                ability::TeslaTower::can_use(board, &from, &info)
                            }
                            (Piece::Wall(_), _) => false,
                            (Piece::Warlock(_), Action::Move { from, to }) => {
                                pattern::magician_move(&from, &to)
                            }
                            (Piece::Warlock(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Warlock(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Warlock(_), Action::Ability { from, info }) => {
                                ability::Warlock::can_use(board, &from, &info)
                            }
                            (Piece::Portal(_), Action::Move { from: _, to: _ }) => false,
                            (Piece::Portal(_), Action::Take { from: _, to: _ }) => false,
                            (Piece::Portal(_), Action::Attack { from: _, to: _ }) => false,
                            (Piece::Portal(_), Action::Ability { from, info }) => {
                                ability::Portal::can_use(board, &from, &info)
                            }
                        }
                }
            }
        }
    }
    #[test]
    fn assets_preserve_action_patterns() {
        let constructors: &[fn(Color) -> Piece] = &[
            Piece::pawn,
            Piece::knight,
            Piece::bishop,
            Piece::rook,
            Piece::queen,
            Piece::king,
            Piece::archer,
            Piece::ballista,
            Piece::builder,
            Piece::cannon,
            Piece::catapult,
            Piece::crazy_pawn,
            Piece::magician,
            Piece::paladin,
            Piece::ram,
            Piece::shield_bearer,
            Piece::ship,
            Piece::super_pawn,
            Piece::tesla_tower,
            Piece::wall,
            Piece::warlock,
            Piece::portal,
        ];
        assert_eq!(definitions().len(), constructors.len());
        for constructor in constructors {
            for color in [Color::White, Color::Black] {
                for blocked in [false, true] {
                    let mut board = Board::default();
                    let from = Pos::new(3, 3);
                    let piece = constructor(color.clone());
                    board.get_mut(&from).unwrap().replace(piece.clone());
                    if blocked {
                        for pos in [Pos::new(3, 4), Pos::new(4, 4), Pos::new(2, 3)] {
                            board
                                .get_mut(&pos)
                                .unwrap()
                                .replace(Piece::wall(Color::Black));
                        }
                    }
                    for to in board.shape().points_iter() {
                        let action = Action::Ability {
                            from: from.clone(),
                            info: Info::Pos(to.clone()),
                        };
                        assert_eq!(
                            piece.can_do(&board, action.clone()),
                            piece.legacy_can_do(&board, action),
                            "{} ability at {to:?}",
                            piece.definition().unwrap().id
                        );
                        for action in [
                            Action::Move {
                                from: from.clone(),
                                to: to.clone(),
                            },
                            Action::Take {
                                from: from.clone(),
                                to: to.clone(),
                            },
                            Action::Attack {
                                from: from.clone(),
                                to: to.clone(),
                            },
                        ] {
                            assert_eq!(
                                piece.can_do(&board, action.clone()),
                                piece.legacy_can_do(&board, action.clone()),
                                "{} {color:?} {action:?} blocked={blocked}",
                                piece.definition().unwrap().id
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_misspelled_fields() {
        assert!(
            PieceDefinition::from_ron(r#"(id: "bad", ability_action: Some((cost: (2))))"#).is_err()
        );
    }

    #[test]
    fn instances_have_independent_state_and_asset_metadata() {
        let mut first = Piece::ballista(Color::White);
        first.add_type(Type::Immune);
        let second = Piece::ballista(Color::Black);
        assert!(!second.is_immune());
        assert_eq!(second.data().unwrap().get_strength(), 3);
        assert_eq!(ability::King.data().cost, Mana(2));
        assert_eq!(ability::Knight.data().cooldown, Time::rounds(10));
    }
}
