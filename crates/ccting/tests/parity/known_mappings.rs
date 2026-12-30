use crate::known_difference::KnownDifference;

pub fn known_mappings(known: &[KnownDifference], version: &str) -> Vec<(String, String)> {
    known
        .iter()
        .filter_map(|row| row.normalise.as_ref())
        .map(|(from, to)| (from.replace("{version}", version), to.clone()))
        .collect()
}
