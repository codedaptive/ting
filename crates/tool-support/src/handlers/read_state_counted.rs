use ::store::{StateRead, StoreError};

use crate::project::IndexedProject;

pub fn read_state_counted<T>(
    project: &IndexedProject,
    mut read: impl FnMut(&IndexedProject) -> Result<T, StoreError>,
) -> Result<(StateRead<T>, usize), StoreError> {
    let mut pending = 0;
    let outcome = project.read_state(|p| {
        let result = read(p);
        let counts = p.graph().store().counts();
        pending = counts.as_ref().map_or(0, |counts| counts.pending_references);
        let value = result?;
        counts?;
        Ok(value)
    })?;
    Ok((outcome, pending))
}
