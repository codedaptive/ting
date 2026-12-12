use super::SeedError;

pub fn wal_verdict(before: Option<u64>, after: Option<u64>) -> Result<(), SeedError> {
    let (before, after) = (before.unwrap_or(0), after.unwrap_or(0));
    if before == 0 && after == 0 {
        return Ok(());
    }
    Err(SeedError::SourceBusy(format!(
        "the source WAL held {before} bytes before the copy and {after} after"
    )))
}
