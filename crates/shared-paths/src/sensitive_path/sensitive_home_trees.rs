//! Sensitive home trees, including a linked home and linked credential directories.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::fold_path_case::fold_path_case;
use super::native_real_path::native_real_path;
use crate::resolve_path;

// Fork src/utils.ts:55-62: reuse these trees for two seconds to avoid repeated filesystem lookups
// while noticing changed links soon.
const SENSITIVE_HOME_DIRS: &[&str] = &[".ssh", ".gnupg", ".aws", ".config"];
const SENSITIVE_HOME_TTL_MS: u64 = 2_000;

struct HomeCache {
    home: String,
    expires: Instant,
    trees: Vec<String>,
}

/// Fork src/utils.ts:310-326 keeps one cache slot keyed by the home's spelling.
pub(super) fn sensitive_home_trees(home: Option<&Path>) -> Vec<String> {
    static CACHE: Mutex<Option<HomeCache>> = Mutex::new(None);
    let Some(home) = home else {
        return Vec::new();
    };
    let now = Instant::now();
    let mut cache = CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(hit) = cache.as_ref() {
        if hit.home == home.to_string_lossy() && now < hit.expires {
            return hit.trees.clone();
        }
    }
    let mut trees = HashSet::new();
    let real_home = native_real_path(home);
    for dir in SENSITIVE_HOME_DIRS {
        // Fork src/utils.ts:317-323 includes lexical, real-home, and real-folder spellings.
        let spelled = resolve_path(Path::new(""), &home.join(dir));
        trees.insert(fold_path_case(&spelled.to_string_lossy()));
        if let Some(real_home) = &real_home {
            trees.insert(fold_path_case(&real_home.join(dir).to_string_lossy()));
        }
        if let Some(real) = native_real_path(&spelled) {
            trees.insert(fold_path_case(&real.to_string_lossy()));
        }
    }
    let trees: Vec<String> = trees.into_iter().collect();
    *cache = Some(HomeCache {
        home: home.to_string_lossy().into_owned(),
        expires: now + Duration::from_millis(SENSITIVE_HOME_TTL_MS),
        trees: trees.clone(),
    });
    trees
}
