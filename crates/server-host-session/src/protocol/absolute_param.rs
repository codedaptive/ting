//! `absolute_param`: an absolute path a CLI control request carries.

use ::server_core_wire::protocol::{ErrorCode, NOT_INITIALIZED};
use serde_json::Value;
use std::path::{Path, PathBuf};
use ::host_lock::writer::{RebuildInProgress, rebuild_in_progress_in};
use ::store::location::is_initialized_in;

/// The absolute path in `params[key]`, or the invalid-params error naming `key`: missing, not a string or blank
/// ("Missing <key>"), or not absolute ("The <key> must be an absolute path: <value>").
pub(super) fn absolute_param<'a>(params: Option<&'a Value>, key: &str) -> Result<&'a Path, (ErrorCode, String)> {
    let value = match params.and_then(|p| p.get(key)).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => value,
        _ => return Err((ErrorCode::InvalidParams, format!("Missing {key}"))),
    };
    if !Path::new(value).is_absolute() {
        return Err((ErrorCode::InvalidParams, format!("The {key} must be an absolute path: {value}")));
    }
    Ok(Path::new(value))
}

/// The root whose first build is in progress (spec rule 39), so that no finished index exists there yet, in the
/// request's raw data folder `folder`: `rebuild_in_progress_in` answers `FirstBuild`, the same rule the CLI's
/// rebuild warning stays silent on. When `start_is_root`, `start` alone. Otherwise the nearest of `start` and its
/// ancestors with a first build, where the walk stops at the first directory with an initialized index that is not
/// a first build (`is_initialized_in`): that is the index the command answers from, so it gives None. None when
/// there is no first build.
pub(super) fn first_build_root(start: &Path, start_is_root: bool, folder: Option<&str>) -> Option<PathBuf> {
    let first_build = |dir: &Path| rebuild_in_progress_in(dir, folder) == Some(RebuildInProgress::FirstBuild);
    if start_is_root {
        return first_build(start).then(|| start.to_path_buf());
    }
    for dir in start.ancestors() {
        if first_build(dir) {
            return Some(dir.to_path_buf());
        }
        if is_initialized_in(dir, folder) {
            return None;
        }
    }
    None
}

/// The error for a CLI request whose start `at` has no initialized index picked for it, or is not covered by
/// the index picked: invalid params, "Ting not initialized in <at>", named `NOT_INITIALIZED` so
/// the CLI prints its command's own text.
pub(super) fn not_initialized_error(at: &Path) -> (ErrorCode, String, Option<&'static str>) {
    let message = format!("Ting not initialized in {}", at.display());
    (ErrorCode::InvalidParams, message, Some(NOT_INITIALIZED))
}
