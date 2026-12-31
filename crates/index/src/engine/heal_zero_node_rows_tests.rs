// codechi:test rit
use super::engine_test_support::{hand_store, node};
use super::heal_zero_node_rows::heal_zero_node_rows;
use ::shared::{ExtractionError, FileRecord, Language, Severity};
use ::store::{Store, StoreBatch, StoreError};

fn record(path: &str, language: Language, node_count: u32, errors: Option<Vec<ExtractionError>>) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("hash of {path}"),
        language,
        size: 10,
        modified_at: 100,
        indexed_at: 1,
        node_count,
        errors,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

fn skip_marker() -> ExtractionError {
    ExtractionError {
        message: "file too large".into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Error,
        code: None,
    }
}

fn paths(store: &Store) -> Vec<String> {
    store.all_files().unwrap().into_iter().map(|f| f.path).collect()
}

/// Heals `store` with a `before_delete` that records the paths present when it is called and returns `fail`'s error.
fn heal(store: &Store, fail: bool) -> (Result<Vec<String>, StoreError>, Vec<Vec<String>>) {
    let mut seen = Vec::new();
    let healed = heal_zero_node_rows(store, &mut || {
        seen.push(paths(store));
        if fail { Err(StoreError::NoIndex { path: "refused".into() }) } else { Ok(()) }
    });
    (healed, seen)
}

#[test]
fn rit_heal_zero_node_rows() {
    let wiped = || record("wiped.py", Language::Python, 0, None);
    let full = || record("full.rs", Language::Rust, 3, None);
    let yaml = || record("config.yaml", Language::Yaml, 0, None);
    // (case, records, before_delete fails, healed, before_delete saw (paths at its call), paths left)
    let rows: [(&str, Vec<FileRecord>, bool, Option<Vec<&str>>, Vec<Vec<&str>>, Vec<&str>); 4] = [
        (
            "only error-free zero-node rows of symbol languages go; before_delete once, before the first delete",
            vec![
                wiped(),
                record("no-errors.rs", Language::Rust, 0, Some(Vec::new())),
                record("skipped.rs", Language::Rust, 0, Some(vec![skip_marker()])),
                yaml(),
                record("page.twig", Language::Twig, 0, None),
                record("app.properties", Language::Properties, 0, None),
                record("full.rs", Language::Rust, 1, None),
            ],
            false,
            Some(vec!["no-errors.rs", "wiped.py"]),
            vec![vec!["app.properties", "config.yaml", "full.rs", "no-errors.rs", "page.twig", "skipped.rs", "wiped.py"]],
            vec!["app.properties", "config.yaml", "full.rs", "page.twig", "skipped.rs"],
        ),
        ("nothing to heal: before_delete is never called", vec![full(), yaml()], false, Some(vec![]), vec![], vec!["config.yaml", "full.rs"]),
        ("nothing to heal: a failing before_delete is never called", vec![full()], true, Some(vec![]), vec![], vec!["full.rs"]),
        (
            "before_delete's error stops the heal with no row deleted",
            vec![full(), wiped()],
            true,
            None,
            vec![vec!["full.rs", "wiped.py"]],
            vec!["full.rs", "wiped.py"],
        ),
    ];
    for (case, records, fail, healed, seen, left) in rows {
        let (_dir, store) = hand_store("heal-zero-node-rows", &[node("full", "full.rs", "full", 1)], &[]);
        store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() }).unwrap();
        let revision = store.revision().unwrap();
        let (result, calls) = heal(&store, fail);
        assert_eq!(result.ok(), healed.map(|h| h.into_iter().map(String::from).collect::<Vec<_>>()), "{case}");
        assert_eq!(calls, seen, "{case}");
        assert_eq!(paths(&store), left, "{case}");
        assert_eq!(store.nodes_by_file("full.rs").unwrap().len(), 1, "{case}: a row with nodes keeps them");
        if left.len() == records.len() {
            assert_eq!(store.revision().unwrap(), revision, "{case}: no delete was committed");
        }
    }
}

#[test]
fn rit_a_store_that_cannot_write_returns_its_error() {
    let (dir, writer) = hand_store("heal-zero-node-rows-reader", &[], &[]);
    let wiped = [record("wiped.py", Language::Python, 0, None)];
    writer.write_batch(&StoreBatch { files: &wiped, ..StoreBatch::default() }).unwrap();
    let reader = Store::open_reader(&dir.join("index.db")).unwrap();
    assert!(heal_zero_node_rows(&reader, &mut || Ok(())).is_err(), "a reader refuses the delete");
    assert_eq!(paths(&writer), ["wiped.py"]);
}
