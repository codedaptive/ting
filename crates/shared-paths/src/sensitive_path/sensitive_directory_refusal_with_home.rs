//! Sensitive-root checks with an explicit home for isolated callers.

use std::path::Path;

use super::fold_path_case::fold_path_case;
use super::is_same_or_under::is_same_or_under;
use super::native_real_path::native_real_path;
use super::resolved_path::resolved_path;
use super::sensitive_home_trees::sensitive_home_trees;
use super::sensitive_paths::SENSITIVE_PATHS;
use super::sensitive_system_paths::sensitive_system_paths;
#[cfg(windows)]
use super::strip_win32_namespace_prefix::strip_win32_namespace_prefix;

/// Fork src/utils.ts:369-399 checks all system candidates before checking any home tree.
pub fn sensitive_directory_refusal_with_home(dir_path: &Path, home: Option<&Path>) -> Option<String> {
    let requested = resolved_path(dir_path);
    let resolved = requested.to_string_lossy().into_owned();
    // Fork src/utils.ts:263-270,371: on Windows a `\\?\` or `\\.\` prefix is stripped before
    // resolving, so `\\?\C:\Windows` is checked as `C:\Windows`; refusals still name the spelling
    // the caller gave. The strip keeps every UTF-16 unit, so realpath below sees the exact path.
    #[cfg(windows)]
    let lexical = resolved_path(&strip_win32_namespace_prefix(dir_path));
    #[cfg(not(windows))]
    let lexical = requested;
    let lexical_spelling = lexical.to_string_lossy().into_owned();
    // Fork src/utils.ts:277-283,372-374: failed realpath leaves the lexical check intact.
    let real = native_real_path(&lexical).map(|real| real.to_string_lossy().into_owned());
    let mut candidates = vec![lexical_spelling.clone()];
    candidates.extend(real.filter(|real| *real != lexical_spelling));
    // Fork src/utils.ts:375-376 keeps the requested spelling and names a differing real target.
    let named = |candidate: &str| {
        if candidate == resolved {
            resolved.clone()
        } else {
            format!("{resolved} (resolves to {candidate})")
        }
    };
    let system_paths = sensitive_system_paths();
    for candidate in &candidates {
        // Fork src/utils.ts:381-386 lowercases the literal system-set check on every platform.
        if SENSITIVE_PATHS.contains(&candidate.as_str())
            || SENSITIVE_PATHS.contains(&candidate.to_lowercase().as_str())
            || system_paths.contains(&fold_path_case(candidate))
        {
            return Some(format!(
                "Refusing to operate on sensitive system directory: {}",
                named(candidate)
            ));
        }
    }
    let home_trees = sensitive_home_trees(home);
    for candidate in &candidates {
        // Fork src/utils.ts:390-395 refuses home trees recursively, including missing descendants.
        let folded = fold_path_case(candidate);
        if home_trees.iter().any(|tree| is_same_or_under(&folded, tree)) {
            return Some(format!(
                "Refusing to operate on sensitive directory: {}",
                named(candidate)
            ));
        }
    }
    None
}
