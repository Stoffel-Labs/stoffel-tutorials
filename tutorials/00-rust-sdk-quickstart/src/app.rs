use std::path::PathBuf;
use std::time::Duration;

use stoffel::prelude::*;

use crate::client::VoterClient;
use crate::domain::{ApprovalRound, LaunchApprovalDecision, LaunchProposal};
use crate::repository::ApprovalRepository;
use crate::stoffel_bindings::ProgramManifest;

#[derive(Debug, Clone)]
pub struct LaunchApprovalRequest {
    pub round: ApprovalRound,
    pub private_vote_payloads: Vec<VoterClient>,
}

impl LaunchApprovalRequest {
    pub fn from_clients(proposal: LaunchProposal, private_vote_payloads: Vec<VoterClient>) -> Self {
        let voters = private_vote_payloads
            .iter()
            .map(VoterClient::public_voter)
            .collect();
        Self {
            round: ApprovalRound::new(proposal, voters),
            private_vote_payloads,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LocalMpcConfig {
    pub parties: usize,
    pub threshold: usize,
    pub timeout: Duration,
}

impl Default for LocalMpcConfig {
    fn default() -> Self {
        Self {
            parties: 5,
            threshold: 1,
            timeout: Duration::from_secs(180),
        }
    }
}

pub struct StoffelPrivateTallyEngine {
    program_path: PathBuf,
    local_mpc: LocalMpcConfig,
}

impl StoffelPrivateTallyEngine {
    pub fn new(program_path: impl Into<PathBuf>, local_mpc: LocalMpcConfig) -> Self {
        Self {
            program_path: program_path.into(),
            local_mpc,
        }
    }

    pub async fn tally_yes_votes(&self, voters: &[VoterClient]) -> stoffel::Result<usize> {
        let mut builder = Stoffel::compile_file(&self.program_path)?
            .manifest::<ProgramManifest>()
            .parties(self.local_mpc.parties)
            .threshold(self.local_mpc.threshold)
            .honeybadger();

        for voter in voters {
            builder = builder.with_client_input(voter.client_slot, &voter.input_values());
        }

        let runtime = builder.build()?;
        runtime.validate_client_inputs()?;

        let values = runtime
            .local_network()
            .entry("main")
            .timeout(self.local_mpc.timeout)
            .run()
            .await?;

        decode_yes_votes(&values)
    }
}

pub struct PrivateLaunchApprovalApp {
    tally_engine: StoffelPrivateTallyEngine,
    repository: ApprovalRepository,
}

impl PrivateLaunchApprovalApp {
    pub fn new(tally_engine: StoffelPrivateTallyEngine, repository: ApprovalRepository) -> Self {
        Self {
            tally_engine,
            repository,
        }
    }

    pub fn repository(&self) -> &ApprovalRepository {
        &self.repository
    }

    pub async fn decide(
        &mut self,
        request: LaunchApprovalRequest,
    ) -> stoffel::Result<LaunchApprovalDecision> {
        validate_request(&request)?;
        self.repository.record_round(&request.round);

        let yes_votes = self
            .tally_engine
            .tally_yes_votes(&request.private_vote_payloads)
            .await?;
        let decision = request.round.decide_from_opened_tally(yes_votes);
        self.repository.record_decision(decision.clone());
        Ok(decision)
    }
}

fn validate_request(request: &LaunchApprovalRequest) -> stoffel::Result<()> {
    if request.round.voters.is_empty() {
        return Err(stoffel::Error::InvalidInput(
            "approval request requires at least one voter client".to_owned(),
        ));
    }
    if request.round.proposal.approvals_required == 0
        || request.round.proposal.approvals_required > request.round.voters.len()
    {
        return Err(stoffel::Error::InvalidInput(format!(
            "approvals_required must be in 1..={}, got {}",
            request.round.voters.len(),
            request.round.proposal.approvals_required
        )));
    }
    if request.round.voters.len() != request.private_vote_payloads.len() {
        return Err(stoffel::Error::InvalidInput(format!(
            "public voter roster has {} voters, but {} private payloads were supplied",
            request.round.voters.len(),
            request.private_vote_payloads.len()
        )));
    }

    let mut slots = request
        .round
        .voters
        .iter()
        .map(|voter| voter.client_slot)
        .collect::<Vec<_>>();
    slots.sort_unstable();
    for (expected, actual) in slots.into_iter().enumerate() {
        if actual != expected as u64 {
            return Err(stoffel::Error::InvalidInput(format!(
                "voter client slots must be contiguous from 0 because src/main.stfl loads ClientStore slots 0..n; expected slot {expected}, got {actual}"
            )));
        }
    }

    for public_voter in &request.round.voters {
        let payload = request
            .private_vote_payloads
            .iter()
            .find(|payload| payload.client_slot == public_voter.client_slot)
            .ok_or_else(|| {
                stoffel::Error::InvalidInput(format!(
                    "missing private payload for public client slot {}",
                    public_voter.client_slot
                ))
            })?;
        if payload.voter_id != public_voter.voter_id {
            return Err(stoffel::Error::InvalidInput(format!(
                "private payload for slot {} belongs to {}, but public roster expects {}",
                public_voter.client_slot, payload.voter_id, public_voter.voter_id
            )));
        }
    }

    Ok(())
}

fn decode_yes_votes(values: &[Value]) -> stoffel::Result<usize> {
    let yes_votes = values.first().and_then(Value::as_i64).ok_or_else(|| {
        stoffel::Error::Computation(format!("expected i64 yes-vote count, got {values:?}"))
    })?;

    usize::try_from(yes_votes).map_err(|_| {
        stoffel::Error::Computation(format!(
            "expected non-negative yes-vote count, got {yes_votes}"
        ))
    })
}
