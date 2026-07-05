use rust_sdk_quickstart::app::{
    LaunchApprovalRequest, LocalMpcConfig, PrivateLaunchApprovalApp, StoffelPrivateTallyEngine,
};
use rust_sdk_quickstart::client::{sample_voter_clients, LaunchVote, VoterClient};
use rust_sdk_quickstart::domain::LaunchProposal;
use rust_sdk_quickstart::repository::ApprovalRepository;

fn parse_voter(spec: &str) -> stoffel::Result<VoterClient> {
    let parts = spec.split(':').collect::<Vec<_>>();
    if parts.len() != 4 {
        return Err(stoffel::Error::InvalidInput(format!(
            "voter spec must be id:team:slot:yes|no, got {spec}"
        )));
    }

    let client_slot = parts[2]
        .parse::<u64>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid client slot: {error}")))?;
    let vote = match parts[3] {
        "yes" | "true" | "1" => LaunchVote::Yes,
        "no" | "false" | "0" => LaunchVote::No,
        other => {
            return Err(stoffel::Error::InvalidInput(format!(
                "invalid vote {other}; expected yes or no"
            )))
        }
    };

    Ok(VoterClient::new(client_slot, parts[0], parts[1], vote))
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> stoffel::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let voters = if args.is_empty() {
        sample_voter_clients()
    } else {
        args.iter()
            .map(|spec| parse_voter(spec))
            .collect::<stoffel::Result<Vec<_>>>()?
    };

    let proposal = LaunchProposal::new(
        "feature-flag-private-beta",
        "Enable private beta launch for three design partners",
        "devrel",
        2,
    );
    let request = LaunchApprovalRequest::from_clients(proposal, voters);

    let program_path = format!("{}/src/main.stfl", env!("CARGO_MANIFEST_DIR"));
    let tally_engine = StoffelPrivateTallyEngine::new(program_path, LocalMpcConfig::default());
    let repository = ApprovalRepository::default();
    let mut app = PrivateLaunchApprovalApp::new(tally_engine, repository);
    let decision = app.decide(request).await?;

    println!(
        "proposal {} ({}) requested by {}: {}/{} approvals across {} private voter clients => {}",
        decision.proposal_id,
        decision.title,
        decision.requested_by,
        decision.yes_votes,
        decision.approvals_required,
        decision.public_voter_count,
        if decision.passed { "passed" } else { "blocked" }
    );

    Ok(())
}
