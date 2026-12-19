//! `module_config_stamp_step`: stamp the module-config snapshot after the sync, with the files resolution read.

use ::store::StoreError;

pub(super) fn module_config_stamp_step(
    snapshot: Option<&str>,
    stored: impl FnOnce() -> Result<Option<String>, StoreError>,
    resolve: impl FnOnce(&str) -> String,
    write: impl FnOnce(&str),
) {
    let Some(snapshot) = snapshot else {
        return;
    };
    let Ok(previous) = stored() else {
        return;
    };
    let now = resolve(snapshot);
    if previous.as_deref() != Some(now.as_str()) {
        write(&now);
    }
}
