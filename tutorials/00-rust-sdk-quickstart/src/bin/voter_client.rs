use rust_sdk_quickstart::client::{LaunchVote, VoterClient};

fn parse_vote(raw: &str) -> stoffel::Result<LaunchVote> {
    match raw {
        "yes" | "true" | "1" => Ok(LaunchVote::Yes),
        "no" | "false" | "0" => Ok(LaunchVote::No),
        other => Err(stoffel::Error::InvalidInput(format!(
            "invalid vote {other}; expected yes or no"
        ))),
    }
}

fn main() -> stoffel::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 4 {
        return Err(stoffel::Error::InvalidInput(
            "usage: cargo run -p rust-sdk-quickstart --bin voter_client -- <voter-id> <team> <client-slot> <yes|no>".to_owned(),
        ));
    }

    let client_slot = args[2]
        .parse::<u64>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid client slot: {error}")))?;
    let client = VoterClient::new(client_slot, &args[0], &args[1], parse_vote(&args[3])?);
    println!(
        "client slot {} for voter {} ({}) will submit private payload {:?}",
        client.client_slot,
        client.voter_id,
        client.team,
        client.input_values()
    );
    Ok(())
}
