use std::time::Duration;

use n_party_battleship_tutorial::app::{LocalMpcConfig, PrivateBattleshipService, ShotCommand};
use n_party_battleship_tutorial::client::{
    sample_attacker_client, sample_target_board_client, AttackerClient, TargetBoardClient,
};
use n_party_battleship_tutorial::private::RevealPolicy;

fn parse_cells(input: &str) -> stoffel::Result<Vec<i64>> {
    input
        .split(',')
        .map(|part| {
            part.parse::<i64>().map_err(|error| {
                stoffel::Error::InvalidInput(format!("invalid cell value '{part}': {error}"))
            })
        })
        .collect()
}

fn parse_shot_args(args: &[String]) -> stoffel::Result<(AttackerClient, TargetBoardClient)> {
    if args.is_empty() {
        return Ok((sample_attacker_client(), sample_target_board_client()));
    }
    if args.len() != 5 {
        return Err(stoffel::Error::InvalidInput(
            "usage: cargo run -p n-party-battleship-tutorial -- <attacker_id> <shot_index> <target_id> <board_cells> <hit_mask>; board/hit masks use comma-separated cells".to_owned(),
        ));
    }
    let shot_index = args[1]
        .parse::<i64>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid shot index: {error}")))?;
    let board = parse_cells(&args[3])?;
    let hit_mask = parse_cells(&args[4])?;
    let remaining = board.iter().sum::<i64>() - hit_mask.iter().sum::<i64>();
    Ok((
        AttackerClient::new(0, Box::leak(args[0].clone().into_boxed_str()), shot_index),
        TargetBoardClient::new(
            1,
            Box::leak(args[2].clone().into_boxed_str()),
            board,
            hit_mask,
            remaining,
        ),
    ))
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> stoffel::Result<()> {
    let program_path = format!("{}/src/main.stfl", env!("CARGO_MANIFEST_DIR"));
    let service = PrivateBattleshipService::new(
        program_path,
        LocalMpcConfig::from_env(Duration::from_secs(300)),
    );

    let args: Vec<String> = std::env::args().skip(1).collect();
    let (attacker, target) = parse_shot_args(&args)?;
    let command = ShotCommand {
        reveal_policy: RevealPolicy::PrivateResult,
    };

    let result = service.resolve_shot(&attacker, &target, &command).await?;
    println!(
        "{} shot {} at cell {}: hit={}, fresh_hit={}, sunk={} under {:?}",
        result.attacker,
        result.target,
        attacker.shot_index,
        result.hit,
        result.fresh_hit,
        result.sunk,
        result.reveal_policy
    );
    Ok(())
}
