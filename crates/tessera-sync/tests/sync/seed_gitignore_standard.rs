//! A seeded worktree always uses the standard ignore file.

use ::builder_seed::seed_from_sibling;
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{database_path};
use ::store_handle::Store;

use crate::support::{git, temp_tree, write};

// The standard ignore file (server spec rule 0): a Ting header, then a bare `*`.
const STANDARD: &str = "# Ting data files — local to each machine, not for committing; `*` ignores this folder, this file included.\n*\n";

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_seed_writes_the_standard_gitignore_over_an_old_or_unignoring_source", move || {
        let cases: Vec<_> = [
            ("old", "*\n!.gitignore\n"),
            ("no-wildcard", "# mine\nnode_modules\n"),
            ("custom-wildcard", "# mine\n*\n"),
        ].into_iter().map(|(name, source_ignore)| {
            (name, std::thread::spawn(move || {
                let tree = temp_tree(&format!("seed-gitignore-{name}"));
                let source = tree.root.join("source");
                let target = tree.root.join("target");
                std::fs::create_dir(&source).unwrap();
                git(&source, &["init", "-q"]);
                write(&source, "file.rs", "fn fixture() {}\n");
                git(&source, &["add", "."]);
                git(&source, &["commit", "-q", "-m", "fixture"]);
                git(&source, &["worktree", "add", "-q", "--detach", "../target"]);

                let store = Store::open_writer(&database_path(&source)).unwrap();
                store.set_metadata("fixture", "value", 1).unwrap();
                store.close().unwrap();
                std::fs::write(source.join(DEFAULT_INDEX_DIR).join(".gitignore"), source_ignore).unwrap();

                seed_from_sibling(&target, &source, None, None).unwrap();
                let status = git(&target, &["status", "--porcelain", "--untracked-files=all"]);
                assert!(!status.lines().any(|line| line.starts_with(&format!("?? {DEFAULT_INDEX_DIR}/"))), "{name}: {status}");
                let actual = std::fs::read(target.join(DEFAULT_INDEX_DIR).join(".gitignore")).unwrap();
                assert_eq!(actual, STANDARD.as_bytes(), "{name}: target ignore bytes");
            }))
        }).collect();
        let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    });
}
