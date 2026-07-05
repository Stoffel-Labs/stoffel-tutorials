use std::time::Duration;

use private_matchmaking_tutorial::app::{
    LocalMpcConfig, MatchmakingRound, PrivateMatchmakingService,
};
use private_matchmaking_tutorial::client::{sample_dater_clients, DaterClient};
use private_matchmaking_tutorial::normal::Side;

fn parse_side(input: &str) -> stoffel::Result<Side> {
    match input {
        "proposer" => Ok(Side::Proposer),
        "receiver" => Ok(Side::Receiver),
        other => Err(stoffel::Error::InvalidInput(format!(
            "side must be proposer or receiver, got {other}"
        ))),
    }
}

fn parse_bits(input: &str) -> stoffel::Result<[u8; 2]> {
    let values: Vec<u8> = input
        .split(',')
        .map(|part| {
            part.parse::<u8>().map_err(|error| {
                stoffel::Error::InvalidInput(format!("invalid bit '{part}': {error}"))
            })
        })
        .collect::<stoffel::Result<_>>()?;
    values.try_into().map_err(|values: Vec<u8>| {
        stoffel::Error::InvalidInput(format!("expected 2 bits, got {}", values.len()))
    })
}

fn parse_dater(spec: &str) -> stoffel::Result<DaterClient> {
    let parts: Vec<_> = spec.split(':').collect();
    if parts.len() != 5 {
        return Err(stoffel::Error::InvalidInput(format!(
            "dater spec must be name:slot:side:feature_bits:preference_bits, got {spec}"
        )));
    }
    let slot = parts[1]
        .parse::<u64>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid client slot: {error}")))?;
    Ok(DaterClient::new(
        slot,
        Box::leak(parts[0].to_owned().into_boxed_str()),
        parse_side(parts[2])?,
        parse_bits(parts[3])?,
        parse_bits(parts[4])?,
    ))
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> stoffel::Result<()> {
    let program_path = format!("{}/src/main.stfl", env!("CARGO_MANIFEST_DIR"));
    let service = PrivateMatchmakingService::new(
        program_path,
        LocalMpcConfig::from_env(Duration::from_secs(600)),
    );

    let args: Vec<String> = std::env::args().skip(1).collect();
    let dater_clients = if args.is_empty() {
        sample_dater_clients()
    } else {
        args.iter()
            .map(|spec| parse_dater(spec))
            .collect::<stoffel::Result<_>>()?
    };

    let round = MatchmakingRound {
        round_id: "city-cohort-2026-06",
        dater_clients,
    };

    let result = service.compute_matches(&round).await?;
    println!(
        "matching round {} returned authorized matches:",
        result.round_id
    );
    let mut matches: Vec<_> = result.matches.iter().collect();
    matches.sort_by_key(|(proposer, _)| *proposer);
    for (proposer, receiver) in matches {
        println!("  {proposer} -> {receiver}");
    }
    Ok(())
}
