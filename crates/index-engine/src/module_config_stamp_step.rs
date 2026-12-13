//! `module_config_stamp_step`: stamp the module-config snapshot after the sync, with the files resolution read.

use ::store::StoreError;

/// The fork's `stampModuleConfigSnapshotIfMoved` (fork `4fdda779`, `src/index.ts`:1027-1033, called at :1875, after
/// `finishGitIndexState`): the stored snapshot (`stored`) is read, a new one is taken keeping its keys (`snapshot`),
/// and it goes to `write` only when it differs from the stored one or none is stored. `finish_sync`'s `write` adds it
/// to the sync's finishing pairs, after the git state's. The stamp is advisory, as the fork's try/catch: a read error
/// stops it.
/// `enabled` exists because Tessera's sync differs from the fork's in two ways. The fork's sync has no cancel path,
/// and a resolution error throws before :1875 (`resolveAndPersist` :1391 has no catch), so a cancelled or failed sync
/// must not stamp. With resolution off, stamping would spend a config change before any sync resolves it, the
/// reason `module_config_step` does nothing then.
pub(super) fn module_config_stamp_step(
    enabled: bool,
    stored: impl FnOnce() -> Result<Option<String>, StoreError>,
    snapshot: impl FnOnce(Option<&str>) -> String,
    write: impl FnOnce(&str),
) {
    if !enabled {
        return;
    }
    let Ok(previous) = stored() else {
        return;
    };
    let now = snapshot(previous.as_deref());
    if previous.as_deref() != Some(now.as_str()) {
        write(&now);
    }
}
