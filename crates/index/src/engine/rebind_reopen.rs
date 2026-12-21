use super::check_synthesis::check_synthesis;
use super::synthesis_marks::SynthesisMarks;
use ::store::StoreError;

pub(super) fn rebind_reopen(
    resurrect: impl FnOnce() -> Result<Vec<String>, StoreError>,
    marks: &dyn SynthesisMarks,
    pending: &mut bool,
    stopped: &dyn Fn() -> bool,
    requeue: impl FnOnce() -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    if stopped() {
        return Ok(());
    }
    for file in resurrect()? {
        check_synthesis(marks, pending, &file, None)?;
    }
    if stopped() {
        return Ok(());
    }
    requeue()
}
