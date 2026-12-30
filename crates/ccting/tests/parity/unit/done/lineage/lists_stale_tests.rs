// codechi:test zut
use crate::done::lineage::lists_stale;

const FILE: &str = "parity-lineage/Level0.swift";

#[test]
fn zut_lists_stale() {
    let stale = r#"{"staleFiles":["parity-lineage/Level0.swift"],"completeness":{"reasons":[{"kind":"stale","detail":"x"}]}}"#;
    let other = r#"{"staleFiles":["parity-lineage/Level1.swift"],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"x"}]}}"#;
    let unresolved = r#"{"staleFiles":["parity-lineage/Level0.swift"],"completeness":{"complete":false,"reasons":[{"kind":"unresolved","detail":"x"}]}}"#;
    let no_completeness = r#"{"staleFiles":["parity-lineage/Level0.swift"]}"#;
    for (case, raw, file, expected) in [
        ("json lists the file with a stale reason, no complete key", format!("{stale}\n--- exit 0 ---"), FILE, true),
        ("json lists another file", format!("{other}\n--- exit 0 ---"), FILE, false),
        ("json only an unresolved reason", format!("{unresolved}\n--- exit 0 ---"), FILE, false),
        ("json no completeness", format!("{no_completeness}\n--- exit 0 ---"), FILE, false),
        (
            "text lists the file",
            "May be missing edges: anything at all\nStale: parity-lineage/Level0.swift\nIndex: abc write 1\n--- exit 0 ---"
                .to_owned(),
            FILE,
            true,
        ),
        (
            "text complete",
            "Complete.\nStale: parity-lineage/Level0.swift\nIndex: abc write 1\n--- exit 0 ---".to_owned(),
            FILE,
            false,
        ),
        (
            "text lists another file",
            "May be missing edges: anything at all\nStale: parity-lineage/Level1.swift\nIndex: abc write 1\n--- exit 0 ---"
                .to_owned(),
            FILE,
            false,
        ),
        (
            "text no completeness line before the Stale line",
            "May be missing edges: in the body\nresult\nStale: parity-lineage/Level0.swift\nIndex: abc write 1\n--- exit 0 ---"
                .to_owned(),
            FILE,
            false,
        ),
        (
            "text lists a file the asked one is a prefix of",
            "May be missing edges: x\nStale: parity-lineage/Level0.swift\nIndex: abc write 1\n--- exit 0 ---".to_owned(),
            "parity-lineage/Level0",
            false,
        ),
        (
            "text body line between Stale and Index",
            "May be missing edges: x\nStale: parity-lineage/Level0.swift\nbody line\nIndex: abc write 1\n--- exit 0 ---"
                .to_owned(),
            FILE,
            false,
        ),
        ("empty file", format!("{stale}\n--- exit 0 ---"), "", false),
    ] {
        assert_eq!(lists_stale(&raw, file), expected, "{case}");
    }
}
