//! `check_synthesis`: whether one file a sync writes, removes or reopens makes its synthesis due.

use crate::open_synthesis::open_synthesis;
use crate::synthesis_marks::SynthesisMarks;
use ::store::StoreError;

/// `open_synthesis` for `path` (fork `4fdda779`, `src/index.ts`:1240-1245): unless `pending` is already set, asks
/// `marks.opens` with the file's new `content` (`None` for a removal or a reopen) and, on a yes, calls
/// `marks.mark`, which sets `SYNTHESIS_PENDING_KEY` to `"1"`. Called before the file's rows are replaced or
/// deleted: the store deletes the file's synthesis-input row with them.
pub fn check_synthesis(
    marks: &dyn SynthesisMarks,
    pending: &mut bool,
    path: &str,
    content: Option<&str>,
) -> Result<(), StoreError> {
    open_synthesis(pending, || marks.opens(path, content), || marks.mark())
}
