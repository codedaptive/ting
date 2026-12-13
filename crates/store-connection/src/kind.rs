use persistence_kit::RowStore;
use persistence_kit::SqliteStorage;
use persistence_kit::Storage;
use persistence_kit::TypedValue;
use std::path::Path;
use store_kit::StoreError;
use store_query::text_eq;
use store_schema::LAYER_KIND_KEY;
use store_schema::LAYER_KIND_OVERLAY;
use store_schema::STORE_SCHEMA_VERSION;

/// Read `LAYER_KIND_KEY` from `rows`: one primary-key read of `project_metadata`. `None` reads nothing: no store is
/// recorded in the file yet, so it has no kind. A file is an overlay when the value is `LAYER_KIND_OVERLAY`; an
/// absent key or any other value is an index. An open that asks for an index (`overlay: false`) refuses an overlay
/// with `StoreError::OverlayNeedsBase`; one that asks for an overlay refuses anything else with
/// `StoreError::NotAnOverlay`.
pub(crate) fn require_layer_kind(rows: Option<&dyn RowStore>, path: &Path, overlay: bool) -> Result<(), StoreError> {
    let is_overlay = match rows {
        Some(rows) => layer_kind(rows)?.as_deref() == Some(LAYER_KIND_OVERLAY),
        None => false,
    };
    match (overlay, is_overlay) {
        (false, true) => Err(StoreError::OverlayNeedsBase { path: path.to_path_buf() }),
        (true, false) => Err(StoreError::NotAnOverlay { path: path.to_path_buf() }),
        _ => Ok(()),
    }
}

/// The text under `LAYER_KIND_KEY`, or `None` when it was never set.
fn layer_kind(rows: &dyn RowStore) -> Result<Option<String>, StoreError> {
    let predicate = text_eq("project_metadata", "key", LAYER_KIND_KEY);
    let found = rows
        .query_projected("project_metadata", &["value"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?;
    Ok(found.into_iter().find_map(|row| match row.get("value") {
        Some(TypedValue::Text(value)) => Some(value.clone()),
        _ => None,
    }))
}

/// `require_layer_kind` on a file recording version `found`. A failed, non-busy kind read at another version is
/// ignored: such a file may have no `project_metadata` table, and the version check refuses it.
pub(crate) fn require_recorded_kind(
    storage: &SqliteStorage,
    path: &Path,
    overlay: bool,
    found: i32,
) -> Result<(), StoreError> {
    match require_layer_kind(Some(storage.row_store().as_ref()), path, overlay) {
        Err(error @ StoreError::Kit(_)) if found != STORE_SCHEMA_VERSION && !error.is_busy() => Ok(()),
        kind => kind,
    }
}
