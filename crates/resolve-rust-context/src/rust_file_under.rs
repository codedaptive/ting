//! `rust_file_under`: is a Rust file inside a file's module?

use crate::rust_path_claim::rust_path_claim;
use crate::rust_cx::RustCx;
use std::collections::HashMap;
use std::sync::Arc;
use resolve_rust_layout::rust_parent_dir;

/// How many `#[path]` claims the check follows up from `file`, as the fork does.
const MAX_CLAIMS: usize = 8;

/// Whether the Rust file `file` is inside the module whose file is `owner_file` and whose submodules live under
/// `owner_dir` (fork 4fdda779 name-matcher.ts:3036-3052): below that directory, or loaded by a `#[path]` declaration
/// written inside it, followed up through each file's one claim (fast-mlsirm's `tests/unit/scaling_tests.rs` is
/// `scaling.rs`'s `mod tests`, and sees its private items).
pub fn rust_file_under(file: &str, owner_dir: &str, owner_file: &str, cx: RustCx) -> bool {
    let prefix = format!("{owner_dir}/");
    let mut f = file.to_string();
    for i in 0..MAX_CLAIMS {
        if f.starts_with(&prefix) || (i > 0 && f == owner_file) {
            return true;
        }
        let Some(claim) = rust_path_claim(&f, cx) else {
            return false;
        };
        f = claim.file;
    }
    false
}

/// `rust_files_in`: the project's Rust files directly in a directory.
fn files_by_dir(cx: RustCx) -> Arc<HashMap<String, Arc<Vec<String>>>> {
    if let Some(hit) = cx.memo.files_by_dir.get("") {
        return hit;
    }
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for file in cx.ctx.get_all_files().into_iter().filter(|f| f.ends_with(".rs")) {
        index.entry(rust_parent_dir(&file).to_string()).or_default().push(file);
    }
    let index = index.into_iter().map(|(dir, files)| (dir, Arc::new(files))).collect();
    cx.memo.files_by_dir.put(String::new(), Arc::new(index))
}

/// The project's indexed Rust files directly in `dir` (`""` is the root), in the index's order (fork 4fdda779
/// name-matcher.ts:10192-10208). The index's files are grouped by directory once per memo.
pub(crate) fn rust_files_in(dir: &str, cx: RustCx) -> Arc<Vec<String>> {
    files_by_dir(cx).get(dir).cloned().unwrap_or_default()
}
