use std::ops::ControlFlow;

use ::shared::UnresolvedReference;
use ::store::StoreError;

pub(super) fn drive_phases(
    batch_size: usize,
    next: &mut dyn FnMut(i64, usize, bool) -> Result<Vec<UnresolvedReference>, StoreError>,
    each: &mut dyn FnMut(&[UnresolvedReference]) -> Result<ControlFlow<()>, StoreError>,
) -> Result<ControlFlow<()>, StoreError> {
    for prerequisites in [true, false] {
        let mut after = 0;
        loop {
            let batch = next(after, batch_size.max(1), prerequisites)?;
            let Some(last) = batch.last().and_then(|r| r.row_id) else {
                break;
            };
            after = last;
            if each(&batch)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
    }
    Ok(ControlFlow::Continue(()))
}
