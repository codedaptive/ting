use super::replace_with_overrides::replace_with_overrides;
use ::store::layer_file::LayerFileWrites;
use ::store::{EdgeKey, ReplaceReport};
use ::store::Store;
use ::store::StoreError;
use crate::with_bundle_batch;
use crate::FileBundle;

pub(super) fn replace_bundles(
    store: &Store,
    bundles: &[FileBundle],
    obsolete: &[EdgeKey],
    layer: Option<&dyn LayerFileWrites>,
) -> Result<ReplaceReport, StoreError> {
    let paths: Vec<&str> = bundles.iter().map(|b| b.path.as_str()).collect();
    replace_with_overrides(layer, obsolete, || {
        with_bundle_batch(bundles, |batch| store.replace_file_rows(&paths, batch))
    })
}
