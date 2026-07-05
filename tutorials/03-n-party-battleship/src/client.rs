use stoffel::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttackerClient {
    pub client_slot: u64,
    pub player_id: &'static str,
    pub shot_index: i64,
}

impl AttackerClient {
    pub fn new(client_slot: u64, player_id: &'static str, shot_index: i64) -> Self {
        Self {
            client_slot,
            player_id,
            shot_index,
        }
    }

    pub fn input_values(&self) -> Vec<i64> {
        ShotInputs {
            shot_index: self.shot_index,
        }
        .into_values()
        .into_iter()
        .map(|value| value.as_i64().expect("shot input is encoded as i64"))
        .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetBoardClient {
    pub client_slot: u64,
    pub player_id: &'static str,
    pub board_cells: Vec<i64>,
    pub hit_mask: Vec<i64>,
    pub remaining_ship_cells: i64,
}

impl TargetBoardClient {
    pub fn new(
        client_slot: u64,
        player_id: &'static str,
        board_cells: impl Into<Vec<i64>>,
        hit_mask: impl Into<Vec<i64>>,
        remaining_ship_cells: i64,
    ) -> Self {
        Self {
            client_slot,
            player_id,
            board_cells: board_cells.into(),
            hit_mask: hit_mask.into(),
            remaining_ship_cells,
        }
    }

    pub fn input_values(&self) -> Vec<i64> {
        BoardInputs {
            board_cells: self.board_cells.clone(),
            hit_mask: self.hit_mask.clone(),
            remaining_ship_cells: self.remaining_ship_cells,
        }
        .into_values()
        .into_iter()
        .map(|value| value.as_i64().expect("board input is encoded as i64"))
        .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShotInputs {
    pub shot_index: i64,
}

impl TypedClientInputs for ShotInputs {
    fn into_values(self) -> Vec<Value> {
        vec![Value::I64(self.shot_index)]
    }

    fn value_types() -> Vec<ClientValueType> {
        vec![ClientValueType::Integer]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardInputs {
    pub board_cells: Vec<i64>,
    pub hit_mask: Vec<i64>,
    pub remaining_ship_cells: i64,
}

impl TypedClientInputs for BoardInputs {
    fn into_values(self) -> Vec<Value> {
        self.board_cells
            .into_iter()
            .chain(self.hit_mask)
            .chain([self.remaining_ship_cells])
            .map(Value::I64)
            .collect()
    }

    fn value_types() -> Vec<ClientValueType> {
        // Dynamic board sizes are validated by the app service because the SDK's
        // static value-type trait has no runtime length parameter.
        Vec::new()
    }
}

pub fn sample_attacker_client() -> AttackerClient {
    AttackerClient::new(0, "alice", 2)
}

pub fn sample_target_board_client() -> TargetBoardClient {
    TargetBoardClient::new(1, "bob", vec![0, 1, 1, 0], vec![0, 0, 0, 0], 2)
}
