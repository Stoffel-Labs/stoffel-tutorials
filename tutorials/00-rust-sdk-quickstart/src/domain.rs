#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchProposal {
    pub proposal_id: String,
    pub title: String,
    pub requested_by: String,
    pub approvals_required: usize,
}

impl LaunchProposal {
    pub fn new(
        proposal_id: impl Into<String>,
        title: impl Into<String>,
        requested_by: impl Into<String>,
        approvals_required: usize,
    ) -> Self {
        Self {
            proposal_id: proposal_id.into(),
            title: title.into(),
            requested_by: requested_by.into(),
            approvals_required,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalVoter {
    pub voter_id: String,
    pub team: String,
    pub client_slot: u64,
}

impl ApprovalVoter {
    pub fn new(voter_id: impl Into<String>, team: impl Into<String>, client_slot: u64) -> Self {
        Self {
            voter_id: voter_id.into(),
            team: team.into(),
            client_slot,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRound {
    pub proposal: LaunchProposal,
    pub voters: Vec<ApprovalVoter>,
}

impl ApprovalRound {
    pub fn new(proposal: LaunchProposal, voters: Vec<ApprovalVoter>) -> Self {
        Self { proposal, voters }
    }

    pub fn public_voter_count(&self) -> usize {
        self.voters.len()
    }

    pub fn decide_from_opened_tally(&self, yes_votes: usize) -> LaunchApprovalDecision {
        LaunchApprovalDecision {
            proposal_id: self.proposal.proposal_id.clone(),
            title: self.proposal.title.clone(),
            requested_by: self.proposal.requested_by.clone(),
            yes_votes,
            approvals_required: self.proposal.approvals_required,
            passed: yes_votes >= self.proposal.approvals_required,
            public_voter_count: self.public_voter_count(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchApprovalDecision {
    pub proposal_id: String,
    pub title: String,
    pub requested_by: String,
    pub yes_votes: usize,
    pub approvals_required: usize,
    pub passed: bool,
    pub public_voter_count: usize,
}
