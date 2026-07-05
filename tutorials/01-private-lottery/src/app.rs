use std::path::PathBuf;
use std::time::Duration;

use stoffel::prelude::*;

use crate::client::ParticipantClient;

#[derive(Debug, Clone)]
pub struct LotteryRound {
    pub round_id: &'static str,
    pub participants: Vec<ParticipantClient>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotteryReceipt {
    pub round_id: &'static str,
    pub winner_index: usize,
    pub winner_id: &'static str,
    pub public_participant_count: usize,
}

#[derive(Debug, Clone)]
pub struct LocalMpcConfig {
    pub parties: usize,
    pub threshold: usize,
    pub timeout: Duration,
    pub runner_path: Option<PathBuf>,
}

impl LocalMpcConfig {
    pub fn from_env(timeout: Duration) -> Self {
        Self {
            parties: 5,
            threshold: 1,
            timeout,
            runner_path: std::env::var_os("STOFFEL_RUN_BIN").map(PathBuf::from),
        }
    }
}

pub struct PrivateLotteryApp {
    program_path: PathBuf,
    local_mpc: LocalMpcConfig,
}

impl PrivateLotteryApp {
    pub fn new(program_path: impl Into<PathBuf>, local_mpc: LocalMpcConfig) -> Self {
        Self {
            program_path: program_path.into(),
            local_mpc,
        }
    }

    pub async fn draw(&self, round: &LotteryRound) -> stoffel::Result<LotteryReceipt> {
        if round.participants.is_empty() {
            return Err(stoffel::Error::InvalidInput(
                "lottery round requires at least one participant client".to_owned(),
            ));
        }
        validate_contiguous_client_slots(
            round.participants.iter().map(|client| client.client_slot),
        )?;

        let mut builder = Stoffel::compile_file(&self.program_path)?
            .parties(self.local_mpc.parties)
            .threshold(self.local_mpc.threshold)
            .honeybadger();

        for client in &round.participants {
            builder = builder.with_client_input(client.client_slot, &client.input_values());
        }

        if let Some(path) = &self.local_mpc.runner_path {
            builder = builder.local_runner_path(path);
        }

        let runtime = builder.build()?;
        runtime.validate_client_inputs()?;

        let values = runtime
            .local_network()
            .entry("main")
            .timeout(self.local_mpc.timeout)
            .run()
            .await?;

        let winner_index = decode_i64(&values, "lottery winner index")? as usize;
        let winner_id = round
            .participants
            .get(winner_index)
            .ok_or_else(|| {
                stoffel::Error::Computation(format!(
                    "Stoffel returned winner index {winner_index}, but round has {} participant clients",
                    round.participants.len()
                ))
            })?
            .participant_id;

        Ok(LotteryReceipt {
            round_id: round.round_id,
            winner_index,
            winner_id,
            public_participant_count: round.participants.len(),
        })
    }
}

fn validate_contiguous_client_slots(slots: impl Iterator<Item = u64>) -> stoffel::Result<()> {
    let mut slots = slots.collect::<Vec<_>>();
    slots.sort_unstable();

    for (expected, actual) in slots.into_iter().enumerate() {
        if actual != expected as u64 {
            return Err(stoffel::Error::InvalidInput(format!(
                "lottery participant client slots must be contiguous from 0 so src/main.stfl can load ClientStore slots 0..n; expected slot {expected}, got {actual}"
            )));
        }
    }
    Ok(())
}

fn decode_i64(values: &[Value], label: &str) -> stoffel::Result<i64> {
    values
        .first()
        .and_then(Value::as_i64)
        .ok_or_else(|| stoffel::Error::Computation(format!("expected i64 {label}, got {values:?}")))
}
