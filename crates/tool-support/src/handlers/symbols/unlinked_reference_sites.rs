use ::store::StoreError;

use super::failed_reference_sites::failed_reference_sites;
use super::unlinked_reference_rows;
use crate::project::IndexedProject;

pub fn unlinked_reference_sites(
    project: &IndexedProject,
    names: &[&str],
) -> Result<Vec<(String, u32)>, StoreError> {
    unlinked_reference_rows(project, names).map(failed_reference_sites)
}
