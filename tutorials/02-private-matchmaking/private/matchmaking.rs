use std::collections::HashMap;

use crate::normal::{self, Dater};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participants {
    pub proposers: Vec<&'static str>,
    pub receivers: Vec<&'static str>,
}

pub fn participants_from_daters(daters: &[Dater]) -> Participants {
    let (proposers, receivers) = normal::split_daters(daters);
    Participants {
        proposers: proposers.iter().map(|dater| dater.name).collect(),
        receivers: receivers.iter().map(|dater| dater.name).collect(),
    }
}

pub fn compute_authorized_matches_from_daters(
    daters: &[Dater],
) -> HashMap<&'static str, &'static str> {
    normal::gale_shapley_from_daters(daters)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserOutput {
    pub matched_with: Option<&'static str>,
}

pub fn output_for_user(
    user: &'static str,
    matches: &HashMap<&'static str, &'static str>,
) -> UserOutput {
    if let Some(receiver) = matches.get(user) {
        return UserOutput {
            matched_with: Some(receiver),
        };
    }
    for (proposer, receiver) in matches {
        if *receiver == user {
            return UserOutput {
                matched_with: Some(proposer),
            };
        }
    }
    UserOutput { matched_with: None }
}
