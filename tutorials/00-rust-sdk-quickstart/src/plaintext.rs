use crate::client::{LaunchVote, VoterClient};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaintextTally {
    pub yes_votes: usize,
    pub no_votes: usize,
    pub per_voter_ballots: Vec<(String, LaunchVote)>,
}

pub fn tally_on_trusted_server(voters: &[VoterClient]) -> PlaintextTally {
    let mut yes_votes = 0;
    let mut no_votes = 0;
    let mut per_voter_ballots = Vec::with_capacity(voters.len());

    for voter in voters {
        match voter.vote {
            LaunchVote::Yes => yes_votes += 1,
            LaunchVote::No => no_votes += 1,
        }
        per_voter_ballots.push((voter.voter_id.clone(), voter.vote));
    }

    PlaintextTally {
        yes_votes,
        no_votes,
        per_voter_ballots,
    }
}
