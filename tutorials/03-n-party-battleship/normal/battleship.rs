use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerState {
    pub board: HashSet<&'static str>,
    pub hits: HashSet<&'static str>,
}

impl PlayerState {
    pub fn new(board: HashSet<&'static str>) -> Self {
        Self {
            board,
            hits: HashSet::new(),
        }
    }

    pub fn eliminated(&self) -> bool {
        self.board.is_subset(&self.hits)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotEvent {
    pub attacker: &'static str,
    pub target: &'static str,
    pub cell: &'static str,
    pub hit: bool,
    pub eliminated: bool,
}

#[derive(Debug, Default)]
pub struct Game {
    pub players: HashMap<&'static str, PlayerState>,
    pub combat_log: Vec<ShotEvent>,
}

impl Game {
    pub fn shoot(
        &mut self,
        attacker: &'static str,
        target: &'static str,
        cell: &'static str,
    ) -> ShotEvent {
        assert_ne!(attacker, target, "attacker cannot target self");
        let target_state = self.players.get_mut(target).expect("known target");
        let hit = target_state.board.contains(cell);
        if hit {
            target_state.hits.insert(cell);
        }
        let event = ShotEvent {
            attacker,
            target,
            cell,
            hit,
            eliminated: target_state.eliminated(),
        };
        self.combat_log.push(event.clone());
        event
    }

    pub fn winner(&self) -> Option<&'static str> {
        let active: Vec<_> = self
            .players
            .iter()
            .filter(|(_, state)| !state.eliminated())
            .map(|(name, _)| *name)
            .collect();
        (active.len() == 1).then_some(active[0])
    }
}

pub fn server_visible_state(game: &Game) -> HashMap<&'static str, HashSet<&'static str>> {
    game.players
        .iter()
        .map(|(player, state)| (*player, state.board.clone()))
        .collect()
}
