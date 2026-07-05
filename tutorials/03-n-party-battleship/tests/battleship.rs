use std::collections::{HashMap, HashSet};

use n_party_battleship_tutorial::{normal, private};

#[test]
fn trusted_referee_sees_all_boards() {
    let game = normal::Game {
        players: HashMap::from([
            ("alice", normal::PlayerState::new(HashSet::from(["A1"]))),
            ("bob", normal::PlayerState::new(HashSet::from(["B2"]))),
        ]),
        combat_log: vec![],
    };
    assert_eq!(
        normal::server_visible_state(&game)["alice"],
        HashSet::from(["A1"])
    );
    assert_eq!(
        normal::server_visible_state(&game)["bob"],
        HashSet::from(["B2"])
    );
}

#[test]
fn private_result_policy_hides_cell_from_bystanders() {
    let mut players = HashMap::from([
        (
            "alice",
            private::PrivatePlayerState::new(HashSet::from(["A1"])),
        ),
        (
            "bob",
            private::PrivatePlayerState::new(HashSet::from(["B2"])),
        ),
        (
            "cara",
            private::PrivatePlayerState::new(HashSet::from(["C3"])),
        ),
    ]);
    let view = private::apply_private_shot(
        &mut players,
        "alice",
        "bob",
        "B2",
        private::RevealPolicy::PrivateResult,
    );
    assert!(view.public.contains(&("attacker", "alice".to_string())));
    assert!(view.public.contains(&("target", "bob".to_string())));
    assert!(!view.public.iter().any(|(key, _)| *key == "cell"));
    assert!(view.to_attacker.contains(&("hit", "true".to_string())));
}

#[test]
fn eliminated_and_winner() {
    let mut players = HashMap::from([
        (
            "alice",
            private::PrivatePlayerState::new(HashSet::from(["A1"])),
        ),
        (
            "bob",
            private::PrivatePlayerState::new(HashSet::from(["B2"])),
        ),
    ]);
    let view = private::apply_private_shot(
        &mut players,
        "alice",
        "bob",
        "B2",
        private::RevealPolicy::PublicCombatLog,
    );
    assert!(view.public.contains(&("eliminated", "true".to_string())));
    assert_eq!(private::winner(&players), Some("alice"));
}
