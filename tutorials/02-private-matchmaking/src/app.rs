use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use stoffel::prelude::*;

use crate::client::DaterClient;
use crate::normal::Side;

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

#[derive(Debug, Clone)]
pub struct MatchmakingRound {
    pub round_id: &'static str,
    pub dater_clients: Vec<DaterClient>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchmakingResult {
    pub round_id: &'static str,
    pub matches: HashMap<&'static str, &'static str>,
}

pub struct PrivateMatchmakingService {
    program_path: PathBuf,
    local_mpc: LocalMpcConfig,
}

impl PrivateMatchmakingService {
    pub fn new(program_path: impl Into<PathBuf>, local_mpc: LocalMpcConfig) -> Self {
        Self {
            program_path: program_path.into(),
            local_mpc,
        }
    }

    pub async fn compute_matches(
        &self,
        round: &MatchmakingRound,
    ) -> stoffel::Result<MatchmakingResult> {
        let proposers: Vec<&DaterClient> = round
            .dater_clients
            .iter()
            .filter(|dater| dater.side == Side::Proposer)
            .collect();
        let receivers: Vec<&DaterClient> = round
            .dater_clients
            .iter()
            .filter(|dater| dater.side == Side::Receiver)
            .collect();

        if proposers.is_empty() || proposers.len() != receivers.len() {
            return Err(stoffel::Error::InvalidInput(format!(
                "matching round requires equal nonzero proposer/receiver clients, got {} and {}",
                proposers.len(),
                receivers.len()
            )));
        }
        if proposers.len() > 9 {
            return Err(stoffel::Error::InvalidInput(
                "the tutorial's single-i64 encoded output supports up to 9 proposer/receiver pairs; split larger cohorts or switch to per-client outputs".to_owned(),
            ));
        }
        validate_ordered_client_slots(&proposers, &receivers)?;

        let mut builder = Stoffel::compile_file(&self.program_path)?
            .parties(self.local_mpc.parties)
            .threshold(self.local_mpc.threshold)
            .honeybadger();

        for client in &round.dater_clients {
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

        let encoded = decode_i64(&values, "encoded matching")?;
        Ok(MatchmakingResult {
            round_id: round.round_id,
            matches: decode_matches(encoded, &proposers, &receivers)?,
        })
    }
}

fn decode_matches(
    mut encoded: i64,
    proposers: &[&DaterClient],
    receivers: &[&DaterClient],
) -> stoffel::Result<HashMap<&'static str, &'static str>> {
    let n = proposers.len();
    let mut receiver_indices = vec![0_usize; n];
    for index in (0..n).rev() {
        let receiver_index = (encoded % n as i64) as usize;
        encoded /= n as i64;
        if receiver_index >= receivers.len() {
            return Err(stoffel::Error::Computation(format!(
                "Stoffel returned receiver index {receiver_index}, but round has {} receiver clients",
                receivers.len()
            )));
        }
        receiver_indices[index] = receiver_index;
    }

    Ok(proposers
        .iter()
        .enumerate()
        .map(|(index, proposer)| (proposer.name, receivers[receiver_indices[index]].name))
        .collect())
}

fn validate_ordered_client_slots(
    proposers: &[&DaterClient],
    receivers: &[&DaterClient],
) -> stoffel::Result<()> {
    for (expected, client) in proposers.iter().enumerate() {
        if client.client_slot != expected as u64 {
            return Err(stoffel::Error::InvalidInput(format!(
                "proposer client slots must be contiguous from 0 for src/main.stfl dynamic loading; expected proposer slot {expected}, got {} for {}",
                client.client_slot, client.name
            )));
        }
    }
    for (index, client) in receivers.iter().enumerate() {
        let expected = proposers.len() + index;
        if client.client_slot != expected as u64 {
            return Err(stoffel::Error::InvalidInput(format!(
                "receiver client slots must follow proposer slots for src/main.stfl dynamic loading; expected receiver slot {expected}, got {} for {}",
                client.client_slot, client.name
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
