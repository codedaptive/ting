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
    let checked = resurrect()?
        .iter()
        .try_for_each(|file| check_synthesis(marks, pending, file, None));
    let requeued = requeue();
    checked.and(requeued)
}
