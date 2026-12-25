// codechi:test rit

use ::index::{index_repo, IndexOptions};
use ::repo_state::GitVcs;
use ::search::search::corpus::SearchWriter;
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{StateRead, Store, StoreBatch};
use ::tool_support::handlers::one_state_answer::OneStateAnswer;
use ::tool_support::handlers::one_state_text_with_folder::one_state_text_with_folder;
use ::tool_support::handlers::read_moved_caught_up::read_moved_caught_up;
use ::tool_support::project::IndexedProject;

use super::blast_repo::BlastRepo;

#[test]
fn zit_unsettled_read_names_a_moved_folder() {
    for (name, move_folder) in [
        ("moved", true),
        ("not moved", false),
    ] {
        let repo = BlastRepo::new(name);
        repo.write("src/lib.rs", "pub fn first() {}\n");
        repo.write(".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
        repo.commit("first");
        let recorded = repo.head();
        let db = database_path(&repo.root);
        let store = Store::open_writer(&db).unwrap();
        let mut search = SearchWriter::open(&db).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success, "{name}");
        store.close().unwrap();
        drop(search);

        if move_folder {
            repo.write("src/lib.rs", "pub fn second() {}\n");
            repo.commit("second");
        }
        let head = repo.head();
        let project = IndexedProject::open(&repo.root).unwrap();
        let writer = Store::open_writer(&database_path(&repo.root)).unwrap();
        let writes = writer.write_count().unwrap();
        let mut calls = 0;
        let (outcome, stale, moved, _) = read_moved_caught_up(&project, true, None, |_| {
            calls += 1;
            writer.write_batch_with_metadata(&StoreBatch::default(), &[], 1000).unwrap();
            OneStateAnswer::Answer {
                body: "a row that must not appear".into(),
                tail: String::new(),
                completeness: None,
                used: vec![],
            }
        }).unwrap();
        assert_eq!(calls, 3, "{name}: all reads saw a write");
        assert!(matches!(&outcome, StateRead::Unsettled { .. }), "{name}: expected unsettled");
        assert!(stale.is_empty(), "{name}: unsettled read has no stale files");
        assert_eq!(moved.as_ref().and_then(|m| m.head.as_deref()),
            if move_folder { Some(head.as_str()) } else { None }, "{name}: moved head");
        assert_eq!(moved.is_some(), move_folder, "{name}: folder move");
        let folder = if move_folder { format!("Folder: {head}\n") } else { String::new() };
        let result = one_state_text_with_folder(outcome, &stale, moved.as_ref(), 0);
        assert!(!result.is_error, "{name}: render failed");
        assert_eq!(result.content[0].text, format!(
            "May be missing edges: cut short by the index changing during all 3 reads\n{folder}Index: {recorded} write {writes}"
        ), "{name}: rendered unsettled answer");
    }
}
