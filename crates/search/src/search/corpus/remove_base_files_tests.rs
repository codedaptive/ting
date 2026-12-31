// codechi:test zit
use super::remove_base_files::remove_base_files;
use ::shared::test_support::TempDir;

#[test]
fn remove_base_files_only_removes_the_selected_search_files_generations() {
    let plain = [
        "ccting-search.db",
        "ccting.db",
        "ccting-search-delta.db",
        "ccting-search-base-1.db",
        "ccting-search-base-1.db-wal",
        "ccting-search-base-2.db",
        "ccting-search-base-2.db-wal",
        "ccting-search-base-3.db.tmp",
        "ccting-search-base-12.db",
        "ccting-search-base-12.db-wal",
    ];
    let graphs = [
        "aaaa.search.db",
        "aaaa.search-delta.db",
        "aaaa.search-base-1.db",
        "aaaa.search-base-1.db-wal",
        "aaaa.search-base-1.db-shm",
        "aaaa.search-base-1.db.tmp",
        "aaaa.search-base-1.db.tmp-wal",
        "aaaa.search-base-1.db.shard",
        "aaaa.search-base-2.db",
        "aaaa.search-base-2.db-wal",
        "bbbb.search.db",
        "bbbb.search-base-1.db",
        "bbbb.search-base-2.db",
        "ccting-search-base-1.db",
        "other.txt",
    ];
    let cases: &[(&str, &str, Option<i64>, &[&str], &[&str])] = &[
        (
            "plain keep 2",
            "ccting-search.db",
            Some(2),
            &plain,
            &[
                "ccting-search-base-2.db",
                "ccting-search-base-2.db-wal",
                "ccting-search-delta.db",
                "ccting-search.db",
                "ccting.db",
            ],
        ),
        (
            "plain keep none",
            "ccting-search.db",
            None,
            &plain,
            &["ccting-search-delta.db", "ccting-search.db", "ccting.db"],
        ),
        (
            "graph keep 2",
            "aaaa.search.db",
            Some(2),
            &graphs,
            &[
                "aaaa.search-base-2.db",
                "aaaa.search-base-2.db-wal",
                "aaaa.search-delta.db",
                "aaaa.search.db",
                "bbbb.search-base-1.db",
                "bbbb.search-base-2.db",
                "bbbb.search.db",
                "ccting-search-base-1.db",
                "other.txt",
            ],
        ),
        (
            "graph keep none",
            "aaaa.search.db",
            None,
            &graphs,
            &[
                "aaaa.search-delta.db",
                "aaaa.search.db",
                "bbbb.search-base-1.db",
                "bbbb.search-base-2.db",
                "bbbb.search.db",
                "ccting-search-base-1.db",
                "other.txt",
            ],
        ),
        ("missing folder", "gone/ccting-search.db", None, &[], &[]),
    ];
    let mut failures = Vec::new();
    for &(label, sidecar, keep, initial, expected) in cases {
        let dir = TempDir::new("remove-base");
        for name in initial {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        remove_base_files(&dir.join(sidecar), keep);
        let mut actual: Vec<String> = std::fs::read_dir(&dir.path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        actual.sort();
        if !actual.iter().map(String::as_str).eq(expected.iter().copied()) {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
