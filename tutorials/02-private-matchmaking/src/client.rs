use stoffel::prelude::*;

use crate::normal::{Dater, Side};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaterClient {
    pub client_slot: u64,
    pub name: &'static str,
    pub side: Side,
    pub feature_one_hot: [u8; 2],
    pub preference_one_hot: [u8; 2],
}

impl DaterClient {
    pub fn new(
        client_slot: u64,
        name: &'static str,
        side: Side,
        feature_one_hot: [u8; 2],
        preference_one_hot: [u8; 2],
    ) -> Self {
        Self {
            client_slot,
            name,
            side,
            feature_one_hot,
            preference_one_hot,
        }
    }

    pub fn input_values(&self) -> Vec<i64> {
        DaterInputs {
            feature_one_hot: self.feature_one_hot,
            preference_one_hot: self.preference_one_hot,
        }
        .into_values()
        .into_iter()
        .map(|value| value.as_i64().expect("dater input is encoded as i64"))
        .collect()
    }

    pub fn public_dater_record(&self) -> Dater {
        Dater::new(
            self.name,
            self.side,
            self.feature_one_hot,
            self.preference_one_hot,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DaterInputs {
    pub feature_one_hot: [u8; 2],
    pub preference_one_hot: [u8; 2],
}

impl TypedClientInputs for DaterInputs {
    fn into_values(self) -> Vec<Value> {
        self.feature_one_hot
            .into_iter()
            .chain(self.preference_one_hot)
            .map(|bit| Value::I64(i64::from(bit)))
            .collect()
    }

    fn value_types() -> Vec<ClientValueType> {
        vec![
            ClientValueType::Integer,
            ClientValueType::Integer,
            ClientValueType::Integer,
            ClientValueType::Integer,
        ]
    }
}

pub fn sample_dater_clients() -> Vec<DaterClient> {
    vec![
        DaterClient::new(0, "alice", Side::Proposer, [1, 0], [1, 0]),
        DaterClient::new(1, "bob", Side::Proposer, [0, 1], [1, 0]),
        DaterClient::new(2, "river", Side::Proposer, [1, 0], [0, 1]),
        DaterClient::new(3, "casey", Side::Receiver, [1, 0], [0, 1]),
        DaterClient::new(4, "devon", Side::Receiver, [0, 1], [1, 0]),
        DaterClient::new(5, "emery", Side::Receiver, [1, 0], [1, 0]),
    ]
}
