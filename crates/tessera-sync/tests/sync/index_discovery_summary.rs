//! The discovery summary of a cold build (the files discovery skipped as unsupported and the extensions they came
//! with) and the per-file scanning reports discovery makes before any file is parsed. Builds run through the
//! shared project entry, with the database pinned beside the project root rather than inside it.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::ThreadId;
use std::time::Duration;

use ::source_files_discovery::scan_directory;
use ::source_files_paths::ScanConfig;
use ::store_handle::Store;
use ::index_project::build_project_index;
use ::index_project::sync_project_index;
use ::index_types::IndexOptions;
use ::index_types::IndexPhase;
use ::index_types::IndexProgress;
use ::index_types::IndexResult;
use ::index_types::ResolutionOutcome;
use ::index_types::UnsupportedExtensionCount;

use crate::support::{temp_tree, write};

/// Three supported Rust files and four unsupported files: a Markdown note, a manifest, an upper-case text file (its
/// suffix is read in lowercase) and a backup.
fn mixed_tree(root: &Path) {
    write(root, "src/a.rs", "use crate::b::b;\npub fn a() { b(); }\n");
    write(root, "src/b.rs", "pub fn b() {}\n");
    write(root, "src/lib.rs", "mod a;\nmod b;\n");
    write(root, "README.md", "# notes\n");
    write(root, "package.json", "{}\n");
    write(root, "NOTES.TXT", "todo\n");
    write(root, "old.bak", "old\n");
}

/// The mixed tree's summary: four files, one of each extension, in extension order.
fn mixed_top() -> Vec<UnsupportedExtensionCount> {
    vec![entry(".bak", 1), entry(".json", 1), entry(".md", 1), entry(".txt", 1)]
}

fn entry(ext: &str, count: usize) -> UnsupportedExtensionCount {
    UnsupportedExtensionCount { ext: ext.to_string(), count }
}

fn build(root: &Path, db: &Path, options: &IndexOptions<'_>) -> IndexResult {
    build_project_index(root, db, options, Duration::ZERO, &mut |_| {}, None).unwrap()
}

/// Builds the mixed tree on one thread with one file in flight, setting the cancel flag at the first report that
/// `trigger` picks. Returns the result and how many files the store then holds.
fn cancelled_at(name: &str, trigger: fn(&IndexProgress) -> bool) -> (IndexResult, usize) {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    mixed_tree(&root);
    let db = tree.root.join("index.db");
    let cancel = AtomicBool::new(false);
    let options = IndexOptions { threads: 1, window: 1, ..IndexOptions::default() };
    let mut raise = |p: &IndexProgress| {
        if trigger(p) {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let result = build_project_index(&root, &db, &options, Duration::ZERO, &mut raise, Some(&cancel)).unwrap();
    let files = Store::open_reader(&db).unwrap().counts().unwrap().files;
    (result, files)
}

mod extensions;
mod cancellation;

pub(crate) fn cases(cases: &mut crate::Cases) {
    extensions::cases(cases);
    cancellation::cases(cases);
}
