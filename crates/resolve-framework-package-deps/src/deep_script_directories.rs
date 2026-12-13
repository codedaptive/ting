//! Directories three or more levels down that hold script code (fork frameworks/package-deps.ts:93-119).

use crate::max_manifests::MAX_MANIFESTS;
use std::collections::BTreeSet;

/// Directories probed for a manifest below the first two levels, at most (package-deps.ts:18).
const MAX_DEEP_PROBES: usize = MAX_MANIFESTS * 8;

/// package-deps.ts:21 (`SCRIPT_FILE`): the extensions a JavaScript framework's app is written in.
const SCRIPT_EXTENSIONS: [&str; 15] = [
    "js", "jsx", "ts", "tsx", "cjs", "cjsx", "cts", "ctsx", "mjs", "mjsx", "mts", "mtsx", "vue", "svelte", "astro",
];

/// Every directory at depth 3 or more (`a/b/c/` is 3) that is an ancestor of an indexed script file outside
/// `node_modules`, shallowest level first and sorted within a level, at most [`MAX_DEEP_PROBES`].
pub(crate) fn deep_script_directories(files: &[String]) -> Vec<String> {
    let mut levels: Vec<BTreeSet<&str>> = Vec::new();
    for file in files.iter().filter(|file| is_script_file(file) && !file.contains("node_modules")) {
        for (depth, (slash, _)) in file.match_indices('/').enumerate().map(|(n, m)| (n + 1, m)) {
            if depth < 3 {
                continue;
            }
            if levels.len() <= depth {
                levels.resize_with(depth + 1, BTreeSet::new);
            }
            levels[depth].insert(&file[..=slash]);
        }
    }
    levels.into_iter().flatten().take(MAX_DEEP_PROBES).map(str::to_string).collect()
}

fn is_script_file(file: &str) -> bool {
    file.rsplit_once('.').is_some_and(|(_, ext)| SCRIPT_EXTENSIONS.contains(&ext))
}
