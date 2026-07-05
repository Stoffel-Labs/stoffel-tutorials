use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealPolicy {
    PublicCombatLog,
    PrivateResult,
    DelayedReveal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivatePlayerState {
    pub board: HashSet<&'static str>,
    pub hits: HashSet<&'static str>,
}

impl PrivatePlayerState {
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
pub struct ShotResultView {
    pub public: Vec<(&'static str, String)>,
    pub to_attacker: Vec<(&'static str, String)>,
    pub to_target: Vec<(&'static str, String)>,
    pub sealed_log_entry: Vec<(&'static str, String)>,
}

pub fn apply_private_shot(
    players: &mut HashMap<&'static str, PrivatePlayerState>,
    attacker: &'static str,
    target: &'static str,
    cell: &'static str,
    policy: RevealPolicy,
) -> ShotResultView {
    let target_state = players.get_mut(target).expect("known target");
    let hit = target_state.board.contains(cell);
    if hit {
        target_state.hits.insert(cell);
    }
    let eliminated = target_state.eliminated();

    match policy {
        RevealPolicy::PublicCombatLog => ShotResultView {
            public: vec![
                ("attacker", attacker.to_string()),
                ("target", target.to_string()),
                ("cell", cell.to_string()),
                ("hit", hit.to_string()),
                ("eliminated", eliminated.to_string()),
            ],
            to_attacker: vec![],
            to_target: vec![],
            sealed_log_entry: vec![],
        },
        RevealPolicy::PrivateResult => ShotResultView {
            public: vec![
                ("attacker", attacker.to_string()),
                ("target", target.to_string()),
            ],
            to_attacker: vec![
                ("cell", cell.to_string()),
                ("hit", hit.to_string()),
                ("eliminated", eliminated.to_string()),
            ],
            to_target: vec![
                ("cell", cell.to_string()),
                ("hit", hit.to_string()),
                ("eliminated", eliminated.to_string()),
            ],
            sealed_log_entry: vec![],
        },
        RevealPolicy::DelayedReveal => ShotResultView {
            public: vec![
                ("attacker", attacker.to_string()),
                ("target", target.to_string()),
            ],
            to_attacker: vec![
                ("hit", hit.to_string()),
                ("eliminated", eliminated.to_string()),
            ],
            to_target: vec![],
            sealed_log_entry: vec![
                ("attacker", attacker.to_string()),
                ("target", target.to_string()),
                ("cell", cell.to_string()),
                ("hit", hit.to_string()),
                ("eliminated", eliminated.to_string()),
            ],
        },
    }
}

pub fn winner(players: &HashMap<&'static str, PrivatePlayerState>) -> Option<&'static str> {
    let active: Vec<_> = players
        .iter()
        .filter(|(_, state)| !state.eliminated())
        .map(|(name, _)| *name)
        .collect();
    (active.len() == 1).then_some(active[0])
}
