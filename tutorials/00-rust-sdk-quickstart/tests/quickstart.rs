use rust_sdk_quickstart::app::LaunchApprovalRequest;
use rust_sdk_quickstart::client::{sample_voter_clients, LaunchVote, VoterClient};
use rust_sdk_quickstart::domain::LaunchProposal;
use rust_sdk_quickstart::plaintext::tally_on_trusted_server;
use rust_sdk_quickstart::repository::ApprovalRepository;

#[test]
fn trusted_server_baseline_sees_each_vote() {
    let voters = sample_voter_clients();
    let tally = tally_on_trusted_server(&voters);

    assert_eq!(tally.yes_votes, 2);
    assert_eq!(tally.no_votes, 1);
    assert_eq!(
        tally.per_voter_ballots,
        vec![
            ("alice".to_owned(), LaunchVote::Yes),
            ("bob".to_owned(), LaunchVote::No),
            ("cara".to_owned(), LaunchVote::Yes),
        ]
    );
}

#[test]
fn voter_client_encodes_one_private_input_value() {
    let voter = VoterClient::new(0, "alice", "product", LaunchVote::Yes);
    assert_eq!(voter.input_values(), vec![1]);

    let voter = VoterClient::new(1, "bob", "security", LaunchVote::No);
    assert_eq!(voter.input_values(), vec![0]);
}

#[test]
fn approval_request_separates_public_roster_from_private_payloads() {
    let proposal = LaunchProposal::new("launch-001", "Enable private beta", "devrel", 2);
    let request = LaunchApprovalRequest::from_clients(proposal, sample_voter_clients());

    assert_eq!(request.round.public_voter_count(), 3);
    assert_eq!(request.round.voters[0].voter_id, "alice");
    assert_eq!(request.round.voters[0].team, "product");
    assert_eq!(request.private_vote_payloads[0].input_values(), vec![1]);
}

#[test]
fn repository_records_rounds_and_opened_decisions_without_ballots() {
    let proposal = LaunchProposal::new("launch-001", "Enable private beta", "devrel", 2);
    let round = LaunchApprovalRequest::from_clients(proposal, sample_voter_clients()).round;
    let decision = round.decide_from_opened_tally(2);

    let mut repository = ApprovalRepository::default();
    repository.record_round(&round);
    repository.record_decision(decision.clone());

    assert_eq!(
        repository.round("launch-001").unwrap().public_voter_count(),
        3
    );
    assert_eq!(repository.decision("launch-001"), Some(&decision));
    assert!(decision.passed);
}
