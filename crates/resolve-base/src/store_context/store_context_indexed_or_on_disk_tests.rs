// codechi:test zit
use super::{MemoBounds, StoreContext};
use crate::context::ResolutionContext;
use crate::test_support::TempStore;
use ::shared::{FileRecord, Language};
use ::store::StoreBatch;

fn indexed_project() -> TempStore {
    let t = TempStore::new("file-exists");
    t.store
        .write_batch(&StoreBatch {
            files: &[FileRecord {
                path: "src/a.ts".into(),
                content_hash: "h".into(),
                language: Language::Typescript,
                size: 1,
                modified_at: 0,
                indexed_at: 0,
                node_count: 0,
                errors: None,
                test_level: None,
                generated: None,
                reads_env: None,
            }],
            ..StoreBatch::default()
        })
        .expect("write fixture");
    t
}

#[test]
fn file_exists_answers_for_memo_bounds_and_held_lists() {
    let t = indexed_project();
    assert!(!t.root().join("src/a.ts").exists());
    let cases = [
        ("none", true, false, "src/a.ts", false),
        ("default", false, false, "src/a.ts", true),
        ("held", false, true, "src/a.ts", true),
        ("backslash", false, false, r"src\a.ts", true),
        ("missing", false, false, "src/b.ts", false),
    ];
    let mut failures = Vec::new();
    for (name, no_memo, hold_files, path, expected) in cases {
        let ctx = if no_memo {
            StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none())
        } else {
            StoreContext::new(&t.store, t.root())
        };
        if hold_files {
            ctx.get_all_files();
        }
        let actual = ctx.file_exists(path);
        if actual != expected {
            failures.push(format!("{name}: {path:?}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn file_exists_reads_one_indexed_path_without_loading_all_files() {
    let t = indexed_project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert!(ctx.file_exists("src/a.ts"));
    let profile = ctx.profile();
    assert_eq!(profile.reads.get("file_paths").map_or(0, |c| c.calls), 0);
    assert_eq!(profile.reads.get("disk:is_file").map_or(0, |c| c.calls), 0);
    assert_eq!(profile.reads.get("file_by_path").map_or(0, |c| c.calls), 1);
}
