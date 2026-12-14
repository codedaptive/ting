//! `module_reference_keys`: the module-parked retry keys a changed file can satisfy.

use super::import_path_keys::import_path_keys;

/// `import_path_keys` prefixed with `module:` in the same order. Only an exact `__init__.py` basename adds the
/// third-from-last raw segment, if nonempty and not already present: `app/pkg/sub/__init__.py` also waits under
/// `module:pkg`, as `from app.pkg import sub` does in the fork. No other package or extension rule is inferred.
pub fn module_reference_keys(file_path: &str) -> Vec<String> {
    let mut keys = import_path_keys(file_path);
    let parts: Vec<_> = file_path.split('/').collect();
    if parts.len() >= 3 && parts.last() == Some(&"__init__.py") {
        let above = parts[parts.len() - 3];
        if !above.is_empty() && !keys.iter().any(|key| key == above) {
            keys.push(above.to_owned());
        }
    }
    keys.into_iter().map(|key| format!("module:{key}")).collect()
}
