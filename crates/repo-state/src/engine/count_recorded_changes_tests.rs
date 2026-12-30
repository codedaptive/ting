// codechi:test zut
use std::cell::RefCell;

use super::count_recorded_changes;
use crate::temp_dir;
use ::shared::{FileRecord, Language};
use ::source_files::hash_content;

#[test]
fn counts_only_recorded_paths_when_the_record_is_sufficient() {
    let root = temp_dir("count-recorded");
    std::fs::create_dir(root.join("folder")).unwrap();
    for path in ["edit.rs", "new.rs", "ignored.rs"] {
        std::fs::write(root.join(path), "fn new() {}").unwrap();
    }
    std::fs::write(root.join("same.rs"), "fn old() {}").unwrap();
    std::fs::write(root.join("script"), "print('hi')\n").unwrap();
    std::fs::write(root.join("kept"), "#!/usr/bin/env python3\nprint('hi')\n").unwrap();
    for (case, paths, expected) in [
        ("lost shebang", vec!["script"], Some((0, 0, 1))),
        ("kept shebang", vec!["kept"], Some((0, 1, 0))),
        ("modified", vec!["edit.rs"], Some((0, 1, 0))),
        ("added", vec!["new.rs"], Some((1, 0, 0))),
        ("left out", vec!["new.rs"], Some((0, 0, 0))),
        ("outside", vec!["ignored.rs"], Some((0, 0, 0))),
        ("removed", vec!["gone.rs"], Some((0, 0, 1))),
        ("unchanged", vec!["same.rs"], Some((0, 0, 0))),
        (
            "duplicates",
            vec!["new.rs", "absent.rs", "new.rs"],
            Some((1, 0, 0)),
        ),
        ("empty", vec![], Some((0, 0, 0))),
        ("ignore", vec!["sub/.gitignore"], None),
        ("config", vec!["ccting.json"], None),
        ("nested", vec!["repo/"], None),
        ("directory", vec!["folder"], None),
    ] {
        let reads = RefCell::new(Vec::new());
        let counts = count_recorded_changes(
            &root,
            &paths.into_iter().map(String::from).collect::<Vec<_>>(),
            &mut |batch: &[&str]| {
                reads.borrow_mut().push(batch.iter().map(|p| p.to_string()).collect::<Vec<_>>());
                Ok(batch
                    .iter()
                    .filter(|p| matches!(**p, "edit.rs" | "gone.rs" | "same.rs" | "script" | "kept"))
                    .map(|path| {
                            FileRecord {
                                path: path.to_string(),
                                content_hash: hash_content("fn old() {}"),
                                language: Language::Rust,
                                size: 0,
                                modified_at: 0,
                                indexed_at: 0,
                                node_count: 0,
                                errors: None,
                                test_level: None,
                                generated: None,
                                reads_env: None,
                            }
                    })
                    .collect())
            },
            &|path| {
                assert!(matches!(path, "new.rs" | "ignored.rs" | "script"), "{case}: {path}");
                path == "new.rs"
            },
            &|path| !(case == "left out" && path == "new.rs"),
        )
        .unwrap();
        assert_eq!(
            counts.map(|c| (c.added, c.modified, c.removed)),
            expected,
            "{case}"
        );
        if case == "duplicates" {
            assert_eq!(reads.into_inner(), [["absent.rs", "new.rs"]], "{case}");
        }
    }
}
