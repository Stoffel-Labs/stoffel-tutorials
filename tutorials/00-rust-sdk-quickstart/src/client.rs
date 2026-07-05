use stoffel::prelude::*;

use crate::domain::ApprovalVoter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchVote {
    No,
    Yes,
}

impl LaunchVote {
    pub fn as_i64(self) -> i64 {
        match self {
            Self::No => 0,
            Self::Yes => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoterClient {
    pub client_slot: u64,
    pub voter_id: String,
    pub team: String,
    pub vote: LaunchVote,
}

impl VoterClient {
    pub fn new(
        client_slot: u64,
        voter_id: impl Into<String>,
        team: impl Into<String>,
        vote: LaunchVote,
    ) -> Self {
        Self {
            client_slot,
            voter_id: voter_id.into(),
            team: team.into(),
            vote,
        }
    }

    pub fn public_voter(&self) -> ApprovalVoter {
        ApprovalVoter::new(&self.voter_id, &self.team, self.client_slot)
    }

    pub fn input_values(&self) -> Vec<i64> {
        VoterInputs { vote: self.vote }
            .into_values()
            .into_iter()
            .map(|value| value.as_i64().expect("launch vote is encoded as i64"))
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoterInputs {
    pub vote: LaunchVote,
}

impl TypedClientInputs for VoterInputs {
    fn into_values(self) -> Vec<Value> {
        vec![Value::I64(self.vote.as_i64())]
    }

    fn value_types() -> Vec<ClientValueType> {
        vec![ClientValueType::Integer]
    }
}

pub fn sample_voter_clients() -> Vec<VoterClient> {
    vec![
        VoterClient::new(0, "alice", "product", LaunchVote::Yes),
        VoterClient::new(1, "bob", "security", LaunchVote::No),
        VoterClient::new(2, "cara", "infra", LaunchVote::Yes),
    ]
}
