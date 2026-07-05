use std::collections::{HashMap, VecDeque};

pub type Rankings = HashMap<&'static str, Vec<&'static str>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Proposer,
    Receiver,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dater {
    pub name: &'static str,
    pub side: Side,
    pub feature_one_hot: [u8; 2],
    pub preference_one_hot: [u8; 2],
}

impl Dater {
    pub fn new(
        name: &'static str,
        side: Side,
        feature_one_hot: [u8; 2],
        preference_one_hot: [u8; 2],
    ) -> Self {
        assert_eq!(
            feature_one_hot.iter().sum::<u8>(),
            1,
            "feature vector must be one-hot"
        );
        assert_eq!(
            preference_one_hot.iter().sum::<u8>(),
            1,
            "preference vector must be one-hot"
        );
        Self {
            name,
            side,
            feature_one_hot,
            preference_one_hot,
        }
    }

    pub fn score_candidate(&self, candidate: &Dater) -> u8 {
        self.preference_one_hot[0] * candidate.feature_one_hot[0]
            + self.preference_one_hot[1] * candidate.feature_one_hot[1]
    }
}

pub fn sample_daters() -> Vec<Dater> {
    vec![
        Dater::new("alice", Side::Proposer, [1, 0], [1, 0]),
        Dater::new("bob", Side::Proposer, [0, 1], [1, 0]),
        Dater::new("river", Side::Proposer, [1, 0], [0, 1]),
        Dater::new("casey", Side::Receiver, [1, 0], [0, 1]),
        Dater::new("devon", Side::Receiver, [0, 1], [1, 0]),
        Dater::new("emery", Side::Receiver, [1, 0], [1, 0]),
    ]
}

pub fn split_daters(daters: &[Dater]) -> (Vec<Dater>, Vec<Dater>) {
    let proposers = daters
        .iter()
        .filter(|dater| dater.side == Side::Proposer)
        .cloned()
        .collect();
    let receivers = daters
        .iter()
        .filter(|dater| dater.side == Side::Receiver)
        .cloned()
        .collect();
    (proposers, receivers)
}

pub fn rankings_from_features(
    daters: &[Dater],
) -> (Vec<&'static str>, Vec<&'static str>, Rankings, Rankings) {
    let (proposers, receivers) = split_daters(daters);
    let proposer_names: Vec<_> = proposers.iter().map(|dater| dater.name).collect();
    let receiver_names: Vec<_> = receivers.iter().map(|dater| dater.name).collect();

    let proposer_rankings = proposers
        .iter()
        .map(|proposer| {
            let mut ranked = receivers.iter().collect::<Vec<_>>();
            ranked.sort_by_key(|receiver| std::cmp::Reverse(proposer.score_candidate(receiver)));
            (
                proposer.name,
                ranked.into_iter().map(|receiver| receiver.name).collect(),
            )
        })
        .collect();

    let receiver_rankings = receivers
        .iter()
        .map(|receiver| {
            let mut ranked = proposers.iter().collect::<Vec<_>>();
            ranked.sort_by_key(|proposer| std::cmp::Reverse(receiver.score_candidate(proposer)));
            (
                receiver.name,
                ranked.into_iter().map(|proposer| proposer.name).collect(),
            )
        })
        .collect();

    (
        proposer_names,
        receiver_names,
        proposer_rankings,
        receiver_rankings,
    )
}

pub fn gale_shapley(
    proposers: &[&'static str],
    receivers: &[&'static str],
    proposer_rankings: &Rankings,
    receiver_rankings: &Rankings,
) -> HashMap<&'static str, &'static str> {
    let mut free: VecDeque<&'static str> = proposers.iter().copied().collect();
    let mut next_choice: HashMap<&'static str, usize> = proposers.iter().map(|p| (*p, 0)).collect();
    let mut engaged_to: HashMap<&'static str, &'static str> = HashMap::new();
    let receiver_order: HashMap<&'static str, HashMap<&'static str, usize>> = receivers
        .iter()
        .map(|receiver| {
            let order = receiver_rankings[receiver]
                .iter()
                .enumerate()
                .map(|(index, proposer)| (*proposer, index))
                .collect();
            (*receiver, order)
        })
        .collect();

    while let Some(proposer) = free.pop_front() {
        let choice_index = next_choice[&proposer];
        let receiver = proposer_rankings[&proposer][choice_index];
        next_choice.insert(proposer, choice_index + 1);

        match engaged_to.get(receiver).copied() {
            None => {
                engaged_to.insert(receiver, proposer);
            }
            Some(current) => {
                if receiver_order[receiver][proposer] < receiver_order[receiver][current] {
                    engaged_to.insert(receiver, proposer);
                    free.push_back(current);
                } else {
                    free.push_back(proposer);
                }
            }
        }
    }

    engaged_to
        .into_iter()
        .map(|(receiver, proposer)| (proposer, receiver))
        .collect()
}

pub fn gale_shapley_from_daters(daters: &[Dater]) -> HashMap<&'static str, &'static str> {
    let (proposers, receivers, proposer_rankings, receiver_rankings) =
        rankings_from_features(daters);
    gale_shapley(
        &proposers,
        &receivers,
        &proposer_rankings,
        &receiver_rankings,
    )
}

pub fn platform_visible_daters(daters: &[Dater]) -> &[Dater] {
    daters
}
