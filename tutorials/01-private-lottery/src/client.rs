use stoffel::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipantClient {
    pub client_slot: u64,
    pub participant_id: &'static str,
    pub eligible: bool,
}

impl ParticipantClient {
    pub fn new(client_slot: u64, participant_id: &'static str, eligible: bool) -> Self {
        Self {
            client_slot,
            participant_id,
            eligible,
        }
    }

    pub fn input_values(&self) -> Vec<i64> {
        ParticipantInputs {
            eligible: self.eligible,
        }
        .into_values()
        .into_iter()
        .map(|value| value.as_i64().expect("participant input is encoded as i64"))
        .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticipantInputs {
    pub eligible: bool,
}

impl TypedClientInputs for ParticipantInputs {
    fn into_values(self) -> Vec<Value> {
        vec![Value::I64(i64::from(self.eligible))]
    }

    fn value_types() -> Vec<ClientValueType> {
        vec![ClientValueType::Integer]
    }
}

pub fn sample_participant_clients() -> Vec<ParticipantClient> {
    vec![
        ParticipantClient::new(0, "alice", true),
        ParticipantClient::new(1, "bob", true),
        ParticipantClient::new(2, "cara", true),
    ]
}
