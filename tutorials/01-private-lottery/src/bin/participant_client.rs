use private_lottery_tutorial::client::ParticipantClient;

fn main() -> stoffel::Result<()> {
    let mut args = std::env::args().skip(1);
    let participant_id = args.next().unwrap_or_else(|| "alice".to_owned());
    let client_slot: u64 = args
        .next()
        .unwrap_or_else(|| "0".to_owned())
        .parse()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid client slot: {error}")))?;
    let eligible = args
        .next()
        .unwrap_or_else(|| "true".to_owned())
        .parse::<bool>()
        .map_err(|error| stoffel::Error::InvalidInput(format!("invalid eligible flag: {error}")))?;

    let client = ParticipantClient::new(
        client_slot,
        Box::leak(participant_id.into_boxed_str()),
        eligible,
    );
    println!(
        "participant client {} uses slot {} and contributes private inputs {:?}",
        client.participant_id,
        client.client_slot,
        client.input_values()
    );
    Ok(())
}
