//! `open_synthesis`: mark a sync's synthesis pending the first time something it changes makes synthesis due.

use graph_data::GraphError;

/// The fork's check before a sync changes anything and before each file it writes or removes (fork `4fdda779`,
/// `src/index.ts`:1226-1228, 1240-1245): with `pending` already set, neither closure is called, so a sync asks
/// `opens` (whether synthesis is due) only until the first yes. On a yes, `mark` (the metadata write of `"1"`)
/// runs, and only once it has succeeded is `pending` set. An error from either is returned and leaves `pending`
/// unset.
pub fn open_synthesis(
    pending: &mut bool,
    opens: impl FnOnce() -> Result<bool, GraphError>,
    mark: impl FnOnce() -> Result<(), GraphError>,
) -> Result<(), GraphError> {
    if *pending || !opens()? {
        return Ok(());
    }
    mark()?;
    *pending = true;
    Ok(())
}
