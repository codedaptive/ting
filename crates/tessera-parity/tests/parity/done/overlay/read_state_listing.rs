//! Reads a state listing (`EV/base-state.tsv`, `EV/overlay-state.tsv`).
use super::StateFile;

/// One [`StateFile`] per line `name\tsize\tsha256`, in the listing's order; blank lines are skipped. A line without
/// exactly three tab-separated fields, or whose size is not a number, is an error naming the line.
pub fn read_state_listing(text: &str) -> Result<Vec<StateFile>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| match line.split('\t').collect::<Vec<_>>()[..] {
            [name, size, sha256] => match size.parse() {
                Ok(size) => Ok(StateFile { name: name.into(), size, sha256: sha256.into() }),
                Err(_) => Err(format!("line {}: size {size:?} is not a number: {line:?}", index + 1)),
            },
            _ => Err(format!("line {}: not three tab-separated fields: {line:?}", index + 1)),
        })
        .collect()
}
