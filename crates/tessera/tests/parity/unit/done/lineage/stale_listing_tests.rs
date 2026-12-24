// codechi:test zut
use crate::done::lineage::lists_stale;

const FILE: &str = "parity-lineage/Level0.swift";

#[test]
fn zut_lists_stale() {
    let stale = r#"{"staleFiles":["parity-lineage/Level0.swift"],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"x"}]}}"#;
    let other = r#"{"staleFiles":["parity-lineage/Level1.swift"],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"x"}]}}"#;
    let complete = r#"{"staleFiles":["parity-lineage/Level0.swift"],"completeness":{"complete":true,"reasons":[]}}"#;
    for (case, raw, file, expected) in [
        ("json lists the file", format!("{stale}\n--- exit 0 ---"), FILE, true),
        ("json lists another file", format!("{other}\n--- exit 0 ---"), FILE, false),
        ("json complete", format!("{complete}\n--- exit 0 ---"), FILE, false),
        (
            "text lists the file",
            "Stale: parity-lineage/Level0.swift\nMay be missing edges: 1 stale file\n--- exit 0 ---".to_owned(),
            FILE,
            true,
        ),
        ("text complete", "Stale: parity-lineage/Level0.swift\nComplete.\n--- exit 0 ---".to_owned(), FILE, false),
        ("empty file", format!("{stale}\n--- exit 0 ---"), "", false),
    ] {
        assert_eq!(lists_stale(&raw, file), expected, "{case}");
    }
}
