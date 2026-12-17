use crate::DominantFileResult;

/// Take the two highest useful counts. Only the winner needs at least twenty internal edges.
pub fn dominant_file<'a>(ranked: impl IntoIterator<Item = (&'a str, usize)>) -> Option<DominantFileResult> {
    let mut ranked = ranked.into_iter();
    let (path, edge_count) = ranked.next().filter(|(_, count)| *count >= 20)?;
    Some(DominantFileResult {
        file_path: path.into(),
        edge_count,
        next_edge_count: ranked.next().map_or(0, |(_, count)| count),
    })
}
