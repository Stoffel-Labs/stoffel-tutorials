use std::time::Duration;

use private_lottery_tutorial::app::{LocalMpcConfig, LotteryRound, PrivateLotteryApp};
use private_lottery_tutorial::client::{sample_participant_clients, ParticipantClient};

fn parse_participant(spec: &str) -> stoffel::Result<ParticipantClient> {
    let parts: Vec<_> = spec.split(':').collect();
    if parts.len() != 3 {
        return Err(stoffel::Error::InvalidInput(format!(
            "participant spec must be id:slot:eligible, got {spec}"
        )));
    }
    let slot = parts[1]
        .parse::<u64>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid client slot: {error}")))?;
    let eligible = parts[2]
        .parse::<bool>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid eligibility: {error}")))?;
    Ok(ParticipantClient::new(
        slot,
        Box::leak(parts[0].to_owned().into_boxed_str()),
        eligible,
    ))
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> stoffel::Result<()> {
    let program_path = format!("{}/src/main.stfl", env!("CARGO_MANIFEST_DIR"));
    let app = PrivateLotteryApp::new(
        program_path,
        LocalMpcConfig::from_env(Duration::from_secs(240)),
    );

    let args: Vec<String> = std::env::args().skip(1).collect();
    let participants = if args.is_empty() {
        sample_participant_clients()
    } else {
        args.iter()
            .map(|spec| parse_participant(spec))
            .collect::<stoffel::Result<_>>()?
    };

    let round = LotteryRound {
        round_id: "launch-raffle-001",
        participants,
    };

    let receipt = app.draw(&round).await?;
    println!(
        "lottery round {} returned winner {} at public index {} across {} participant clients",
        receipt.round_id, receipt.winner_id, receipt.winner_index, receipt.public_participant_count
    );
    Ok(())
}
