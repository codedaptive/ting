// codechi:test rit

use ::search::search::corpus::{search_sidecar_path, SearchWriter};
use repo_state::git::temp_dir;
use shared::{Language, Node, NodeKind};
use store::location::DATABASE_FILENAME;

use super::restamp_seed_sidecar::restamp_seed_sidecar;
use super::seed_files::SeedFiles;

mod integration {
    use super::*;

    #[test]
    fn rit_restamp_only_advances_a_current_sidecar_after_a_fill() {
        let node = Node {
            id: "alpha".into(),
            kind: NodeKind::Function,
            name: "alpha".into(),
            qualified_name: "a.rs::alpha".into(),
            file_path: "a.rs".into(),
            language: Language::Rust,
            start_line: 1,
            end_line: 1,
            start_column: 0,
            end_column: 13,
            docstring: None,
            signature: None,
            visibility: None,
            is_exported: None,
            is_async: None,
            is_static: None,
            is_abstract: None,
            decorators: None,
            type_parameters: None,
            return_type: None,
            updated_at: 1,
        };
        for (case, counts_filled, stamp, expected) in [
            ("current", Some((7, 8)), 7, 8),
            ("stale", Some((7, 8)), 4, 4),
            ("unfilled", None, 7, 7),
        ] {
            let root = temp_dir(&format!("restamp-seed-{case}"));
            let db = root.join(DATABASE_FILENAME);
            let mut writer = SearchWriter::open(&db).unwrap();
            writer.rebuild(std::slice::from_ref(&node)).unwrap();
            writer.stamp_content_revision(stamp).unwrap();
            drop(writer);
            let mut files = SeedFiles {
                target: root.to_path_buf(),
                dir: root.to_path_buf(),
                installed_search: vec![search_sidecar_path(&db)],
                db,
                staged: root.join("stage"),
                staged_search: Vec::new(),
                counts_filled,
                gitignore: None,
                wal: None,
                cleaned: false,
            };
            restamp_seed_sidecar(&mut files);
            let mut reopened = SearchWriter::open(&files.db).unwrap();
            assert_eq!(reopened.stamped_content_revision(), Ok(Some(expected)), "{case}");
        }
    }
}
