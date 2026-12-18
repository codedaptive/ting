use super::check_synthesis::check_synthesis;
use super::synthesis_marks::SynthesisMarks;
use ::store::StoreError;

pub(super) fn remove_each(
    paths: &[String],
    files_per_batch: usize,
    cancelled: impl Fn() -> bool,
    marks: &dyn SynthesisMarks,
    pending: &mut bool,
    mut remove: impl FnMut(&[String]) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    for batch in paths.chunks(files_per_batch.max(1)) {
        if cancelled() {
            break;
        }
        for path in batch {
            check_synthesis(marks, pending, path, None)?;
        }
        remove(batch)?;
    }
    Ok(())
}
