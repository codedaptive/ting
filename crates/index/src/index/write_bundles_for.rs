use super::bundle_writes::BundleWrites;
use super::{with_bundle_batch, FileBundle};
use ::store::{BatchReport, StoreError};

pub(crate) fn write_bundles_for(
    store: &dyn BundleWrites,
    held: bool,
    bundles: &[FileBundle],
) -> Result<BatchReport, StoreError> {
    with_bundle_batch(bundles, |batch| if held { store.write_cold_batch(batch) } else { store.write_batch(batch) })
}
