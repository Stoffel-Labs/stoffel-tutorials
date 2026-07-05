#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub participant: &'static str,
    pub ticket: u64,
}

/// Trusted-server draw. The `seed` argument keeps tutorial tests deterministic.
pub fn pick_winner(entries: &[Entry], seed: u64) -> Option<&Entry> {
    if entries.is_empty() {
        return None;
    }
    let index = (seed as usize) % entries.len();
    entries.get(index)
}

pub fn server_visible_facts(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| format!("{}:{}", entry.participant, entry.ticket))
        .collect()
}
