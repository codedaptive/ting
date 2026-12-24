use std::collections::BTreeSet;

pub fn listing_change(before: &str, after: &str) -> Result<(), String> {
    let (before, after) = (paths(before), paths(after));
    let adds: Vec<&str> = after.difference(&before).copied().collect();
    let removes: Vec<&str> = before.difference(&after).copied().collect();
    let parts: Vec<String> = [("adds", adds), ("removes", removes)]
        .into_iter()
        .filter(|(_, changed)| !changed.is_empty())
        .map(|(verb, changed)| format!("{verb} {}", changed.join(", ")))
        .collect();
    if parts.is_empty() {
        return Ok(());
    }
    Err(format!("after {}", parts.join("; ")))
}

fn paths(listing: &str) -> BTreeSet<&str> {
    listing
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.split_once('\t').map_or(line, |(path, _)| path))
        .collect()
}
