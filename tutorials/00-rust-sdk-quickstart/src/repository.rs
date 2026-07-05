use std::collections::HashMap;

use crate::domain::{ApprovalRound, LaunchApprovalDecision};

#[derive(Debug, Default)]
pub struct ApprovalRepository {
    rounds: HashMap<String, ApprovalRound>,
    decisions: HashMap<String, LaunchApprovalDecision>,
}

impl ApprovalRepository {
    pub fn record_round(&mut self, round: &ApprovalRound) {
        self.rounds
            .insert(round.proposal.proposal_id.clone(), round.clone());
    }

    pub fn record_decision(&mut self, decision: LaunchApprovalDecision) {
        self.decisions
            .insert(decision.proposal_id.clone(), decision);
    }

    pub fn decision(&self, proposal_id: &str) -> Option<&LaunchApprovalDecision> {
        self.decisions.get(proposal_id)
    }

    pub fn round(&self, proposal_id: &str) -> Option<&ApprovalRound> {
        self.rounds.get(proposal_id)
    }
}
