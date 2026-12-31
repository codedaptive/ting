// codechi:test zut
use std::cell::RefCell;

use super::{count_plain_changes, PlainScope};
use crate::fake_vcs::FakeVcs;
use crate::{temp_dir, ChangeKind, ChangedPath, Revision, RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};
use ::shared::{FileRecord, Language};
use ::source_files::hash_content;

#[test]
fn counts_plain_candidates_or_defers_to_the_tree() {
    let root = temp_dir("count-plain");
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    for path in [
        "edit.rs",
        "new.rs",
        "left-out.rs",
        "outside.rs",
        "reverted.rs",
        "committed.rs",
        "settled.rs",
        "subroot.rs",
    ] {
        std::fs::write(root.join(path), "fn current() {}").unwrap();
    }
    std::fs::write(root.join("script"), "print('hi')\n").unwrap();
    std::fs::create_dir(root.join("embedded")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("subroot.rs", root.join("link.rs")).unwrap();
    for (path, expected) in [
        ("script", Some((0, 0, 1))),
        ("edit.rs", Some((0, 1, 0))),
        ("new.rs", Some((1, 0, 0))),
        ("left-out.rs", Some((0, 0, 0))),
        ("outside.rs", Some((0, 0, 0))),
        ("deleted.rs", Some((0, 0, 1))),
        ("reverted.rs", Some((0, 1, 0))),
        ("committed.rs", Some((0, 1, 0))),
        ("subroot.rs", Some((0, if cfg!(unix) { 2 } else { 1 }, 0))),
        ("failed.rs", None),
        ("repo/", None),
        ("embedded", None),
        ("sub/.gitignore", None),
        ("gone/.gitignore", Some((0, 0, 0))),
    ] {
        let name = name.clone();
        let link_name = name.clone();
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |dir| {
                Ok(if path == "subroot.rs" {
                    dir.parent().unwrap()
                } else {
                    dir
                }
                .to_owned())
            }),
            revision: Box::new(|_| Ok(Revision("head".into()))),
            changed_between: Box::new(move |_, from, to| {
                assert_eq!((from.0.as_str(), to.0.as_str()), ("stamp", "head"));
                Ok(if path == "committed.rs" {
                    vec![ChangedPath {
                        path: path.into(),
                        kind: ChangeKind::Changed,
                    }]
                } else {
                    vec![]
                })
            }),
            dirty_paths: Box::new(move |_| match path {
                "failed.rs" => Err(VcsError::Unavailable),
                "reverted.rs" | "committed.rs" => Ok(vec![]),
                "subroot.rs" => Ok(vec![format!("{name}/subroot.rs"), "elsewhere/x.rs".into()]),
                _ => Ok(vec![path.into()]),
            }),
            tracked_entries: Box::new(move |_| {
                Ok(if path == "subroot.rs" {
                    vec![TrackedEntry {
                        path: format!("{link_name}/link.rs").into(),
                        kind: RevisionEntryKind::Link,
                        state: WorkTreeState::CheckedOut,
                    }]
                } else {
                    vec![]
                })
            }),
            ..Default::default()
        };
        let plain = PlainScope {
            recorded: Revision("stamp".into()),
            previous: match path {
                "reverted.rs" => vec![path.into()],
                "sub/.gitignore" => vec!["settled.rs".into()],
                _ => vec![],
            },
        };
        let reads = RefCell::new(Vec::new());
        let counts = count_plain_changes(
            &root,
            &vcs,
            &plain,
            &mut |batch: &[&str]| {
                reads.borrow_mut().push(batch.iter().map(|p| p.to_string()).collect::<Vec<_>>());
                Ok(batch
                    .iter()
                    .filter(|p| !matches!(**p, "new.rs" | "left-out.rs" | "outside.rs" | "gone/.gitignore"))
                    .map(|p| FileRecord {
                        path: p.to_string(),
                        content_hash: hash_content("fn indexed() {}"),
                        language: Language::Rust,
                        size: 0,
                        modified_at: 0,
                        indexed_at: 0,
                        node_count: 0,
                        errors: None,
                        test_level: None,
                        generated: None,
                        reads_env: None,
                    })
                    .collect())
            },
            &|p| matches!(p, "new.rs" | "left-out.rs"),
            &|p| p != "left-out.rs",
        )
        .unwrap();
        assert_eq!(
            counts.map(|c| (c.added, c.modified, c.removed)),
            expected,
            "{path}"
        );
        let batches = reads.into_inner();
        if expected.is_some() {
            let read = if path == "subroot.rs" && cfg!(unix) { vec!["link.rs".to_string(), path.to_string()] } else { vec![path.to_string()] };
            assert_eq!(batches, [read], "{path}");
        } else {
            assert!(batches.is_empty(), "{path}");
        }
    }
}
