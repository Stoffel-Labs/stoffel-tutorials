use private_matchmaking_tutorial::client::DaterClient;
use private_matchmaking_tutorial::normal::Side;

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
        stoffel::Error::InvalidInput(format!("expected 2 feature bits, got {}", values.len()))
    })
}
fn parse_side(input: &str) -> stoffel::Result<Side> {
    match input {
        "proposer" => Ok(Side::Proposer),
        "receiver" => Ok(Side::Receiver),
        other => Err(stoffel::Error::InvalidInput(format!(
            "side must be proposer or receiver, got {other}"
        ))),
    }
}

fn main() -> stoffel::Result<()> {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap_or_else(|| "alice".to_owned());
    let client_slot: u64 = args
        .next()
        .unwrap_or_else(|| "0".to_owned())
        .parse()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid client slot: {error}")))?;
    let side = parse_side(&args.next().unwrap_or_else(|| "proposer".to_owned()))?;
    let feature = parse_bits(&args.next().unwrap_or_else(|| "1,0".to_owned()))?;
    let preference = parse_bits(&args.next().unwrap_or_else(|| "1,0".to_owned()))?;

    let client = DaterClient::new(
        client_slot,
        Box::leak(name.into_boxed_str()),
        side,
        feature,
        preference,
    );
    println!(
        "dater client {} uses slot {} and contributes private inputs {:?}",
        client.name,
        client.client_slot,
        client.input_values()
    );
    Ok(())
}
