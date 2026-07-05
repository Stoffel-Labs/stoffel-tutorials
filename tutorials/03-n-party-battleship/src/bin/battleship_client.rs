use n_party_battleship_tutorial::client::{AttackerClient, TargetBoardClient};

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

fn main() -> stoffel::Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "attacker".to_owned());

    match mode.as_str() {
        "attacker" => {
            let player = args.next().unwrap_or_else(|| "alice".to_owned());
            let shot_index: i64 = args
                .next()
                .unwrap_or_else(|| "2".to_owned())
                .parse()
                .map_err(|error| {
                    stoffel::Error::InvalidInput(format!("invalid shot index: {error}"))
                })?;
            let client = AttackerClient::new(0, Box::leak(player.into_boxed_str()), shot_index);
            println!(
                "attacker client {} uses slot {} and contributes private inputs {:?}",
                client.player_id,
                client.client_slot,
                client.input_values()
            );
        }
        "target" => {
            let player = args.next().unwrap_or_else(|| "bob".to_owned());
            let board = parse_cells(&args.next().unwrap_or_else(|| "0,1,1,0".to_owned()))?;
            let hit_mask = parse_cells(&args.next().unwrap_or_else(|| "0,0,0,0".to_owned()))?;
            let remaining: i64 = args
                .next()
                .unwrap_or_else(|| "2".to_owned())
                .parse()
                .map_err(|error| {
                    stoffel::Error::InvalidInput(format!("invalid remaining cells: {error}"))
                })?;
            let client = TargetBoardClient::new(
                1,
                Box::leak(player.into_boxed_str()),
                board,
                hit_mask,
                remaining,
            );
            println!(
                "target-board client {} uses slot {} and contributes private inputs {:?}",
                client.player_id,
                client.client_slot,
                client.input_values()
            );
        }
        other => {
            return Err(stoffel::Error::InvalidInput(format!(
                "mode must be attacker or target, got {other}"
            )));
        }
    }

    Ok(())
}
