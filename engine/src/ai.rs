//! Baseline policies use only public legal actions and the ordinary resolver.
use crate::{
    cards::MatchRng,
    state::{Game, PlayerId},
    ActionIntent, ActionKind, ResolvedAction, RuleError,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiPolicy {
    Random,
    First,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiController {
    pub policy: AiPolicy,
    pub seed: u64,
}

impl Game {
    /// Unlisted seats remain human-controlled. Configure before the first action.
    pub fn with_ai(mut self, seats: Vec<(PlayerId, AiPolicy)>, seed: u64) -> Result<Self, String> {
        if !self.log().is_empty() {
            return Err("configure AI seats before play".into());
        }
        let mut controllers = BTreeMap::new();
        for (player, policy) in seats {
            if self.player(player).is_none()
                || controllers
                    .insert(
                        player,
                        AiController {
                            policy,
                            seed: seed ^ u64::from(player).wrapping_mul(0x9e3779b97f4a7c15),
                        },
                    )
                    .is_some()
            {
                return Err("AI seats must name distinct existing players".into());
            }
        }
        self.state.ai = controllers;
        Ok(self)
    }
    pub fn ai_controller(&self, player: PlayerId) -> Option<&AiController> {
        self.state.ai.get(&player)
    }

    /// All distinct actionable choices; passing is a fallback, not an early exit.
    pub fn ai_legal_actions(&self) -> Vec<ActionIntent> {
        if self.is_over() {
            return vec![];
        }
        if let Some(pending) = self.pending_promotion() {
            return self.legal_actions(pending.piece);
        }
        let owner = self.turn().player;
        let mut actions = Vec::new();
        for card in &self.player(owner).unwrap().cards.hand {
            actions.extend(self.legal_card_plays(*card));
        }
        for piece in self.pieces().filter(|p| p.owner == owner) {
            actions.extend(self.legal_actions(piece.id));
        }
        // Membership only: retain first-seen order so seeds still select the same action.
        // Borrowed keys avoid copying ability names into the membership set.
        let mut seen = BTreeSet::new();
        let mut unique: Vec<_> = actions
            .iter()
            .filter(|action| seen.insert(*action))
            .cloned()
            .collect();
        if unique.is_empty() {
            unique.push(ActionIntent::EndTurn { player: owner });
        }
        unique
    }
    fn first_ai_action(&self) -> Option<ActionIntent> {
        if self.is_over() {
            return None;
        }
        if let Some(pending) = self.pending_promotion() {
            return self.legal_actions(pending.piece).into_iter().next();
        }
        let owner = self.turn().player;
        for card in &self.player(owner)?.cards.hand {
            if let Some(action) = self.legal_card_plays(*card).into_iter().next() {
                return Some(action);
            }
        }
        for kind in [ActionKind::Take, ActionKind::Attack] {
            for piece in self.pieces().filter(|p| p.owner == owner) {
                if let Some(action) = self.legal_piece_actions(piece.id, kind).into_iter().next() {
                    return Some(action);
                }
            }
        }
        for piece in self.pieces().filter(|p| p.owner == owner) {
            if let Some(action) = self.legal_abilities(piece.id).into_iter().next() {
                return Some(action);
            }
        }
        for piece in self.pieces().filter(|p| p.owner == owner) {
            if let Some(action) = self
                .legal_piece_actions(piece.id, ActionKind::Move)
                .into_iter()
                .next()
            {
                return Some(action);
            }
        }
        Some(ActionIntent::EndTurn { player: owner })
    }
    /// Pure selection: repeated previews don't consume random state. The serialized
    /// seed and committed action index define each independent random decision.
    pub fn choose_ai_action(&self) -> Option<ActionIntent> {
        let controller = self.ai_controller(self.turn().player)?;
        match controller.policy {
            AiPolicy::First => self.first_ai_action(),
            AiPolicy::Random => {
                let actions = self.ai_legal_actions();
                if actions.is_empty() {
                    return None;
                }
                let mut rng = MatchRng::new(
                    controller
                        .seed
                        .wrapping_add((self.log().len() as u64).wrapping_mul(0xd1342543de82ef95)),
                );
                Some(actions[rng.below(actions.len() as u64)].clone())
            }
        }
    }
    pub fn play_ai_step(&mut self) -> Result<Option<ResolvedAction>, RuleError> {
        self.choose_ai_action()
            .map(|intent| self.apply(intent))
            .transpose()
    }
    /// Run one seat's turn. A caller-supplied work budget permits responsive UIs;
    /// reaching it pauses without discarding remaining actions or forcing a pass.
    pub fn play_ai_turn(&mut self, max_actions: usize) -> Result<Vec<ResolvedAction>, RuleError> {
        let turn = self.turn().number;
        let mut actions = Vec::new();
        while self.turn().number == turn && actions.len() < max_actions {
            let Some(action) = self.play_ai_step()? else {
                break;
            };
            actions.push(action);
        }
        Ok(actions)
    }
}
