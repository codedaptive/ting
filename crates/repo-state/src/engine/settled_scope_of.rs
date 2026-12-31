use super::{LayerScope, PlainScope, SettledScope};
use ::source_files::ScanConfig;
use ::store::StoreError;

pub(crate) fn settled_scope_of(
    scan: &ScanConfig,
    layer: impl FnOnce() -> Result<Option<LayerScope>, StoreError>,
    plain: impl FnOnce() -> Result<Option<PlainScope>, StoreError>,
) -> Result<Option<SettledScope>, StoreError> {
    if !scan.include.is_empty() || !scan.include_ignored.is_empty() {
        return Ok(None);
    }
    if let Some(scope) = layer()? {
        return Ok(Some(SettledScope::Layer(scope)));
    }
    Ok(plain()?.map(SettledScope::Plain))
}
