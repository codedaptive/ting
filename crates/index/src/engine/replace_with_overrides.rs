use super::drop_or_hide::drop_or_hide;
use ::store::layer_file::LayerFileWrites;
use ::store::{EdgeKey, ReplaceReport, StoreError};

pub(super) fn replace_with_overrides(
    layer: Option<&dyn LayerFileWrites>,
    obsolete: &[EdgeKey],
    replace: impl FnOnce() -> Result<ReplaceReport, StoreError>,
) -> Result<ReplaceReport, StoreError> {
    let Some(layer) = layer else {
        return replace();
    };
    let overrides = drop_or_hide(obsolete, |key| layer.drop_own_edges(std::slice::from_ref(key)))?;
    let report = replace()?;
    if !overrides.is_empty() {
        layer.replace_edge_overrides(&overrides)?;
    }
    Ok(report)
}
