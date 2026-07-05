/// Host-side model of the private lottery boundary.
///
/// The real draw happens in `src/main.stfl`: the MPC program generates private
/// tickets and selects the smallest eligible ticket with secret comparisons. This
/// Rust model is intentionally deterministic so tests can assert the authorized
/// output shape without pretending to prove cryptographic privacy.
pub fn compute_winner<'a>(participants: &'a [&'a str], private_tickets: &[u64]) -> Option<&'a str> {
    if participants.is_empty() || participants.len() != private_tickets.len() {
        return None;
    }
    let (winner_index, _) = private_tickets
        .iter()
        .enumerate()
        .min_by_key(|(_, ticket)| *ticket)?;
    participants.get(winner_index).copied()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotteryOutput<'a> {
    pub winner: &'a str,
}

pub fn authorized_output<'a>(
    participants: &'a [&'a str],
    private_tickets: &[u64],
) -> Option<LotteryOutput<'a>> {
    compute_winner(participants, private_tickets).map(|winner| LotteryOutput { winner })
}
