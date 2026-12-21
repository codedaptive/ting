use super::check_synthesis::check_synthesis;
use super::synthesis_marks::SynthesisMarks;
use ::store::{StopOutcome, StoreError};

pub(super) fn rebind_reopen(
    resurrect: impl FnOnce() -> Result<StopOutcome<Vec<String>>, StoreError>,
    marks: &dyn SynthesisMarks,
    pending: &mut bool,
    requeue: impl FnOnce() -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    let outcome = resurrect()?;
    for file in outcome.value {
        check_synthesis(marks, pending, &file, None)?;
    }
    if outcome.stopped {
        return Ok(());
    }
    requeue()
}
