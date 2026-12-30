// codechi:test zut
use crate::done::lineage::index_state_pins;

#[test]
fn index_state_pins_reads_pins() {
    let rows: [(&str, &str, Result<Vec<&str>, &str>); 7] = [
        (
            "three entries with an exit footer",
            concat!(
                r#"{"indexState":[{"generation":4},{"folder":"lineage-zone","graph":"gz"},"#,
                r#"{"folder":"lineage-develop","graph":"gd"}]}"#,
                "\n--- exit 0 ---"
            ),
            Ok(vec!["generation 4", "lineage-zone graph gz", "lineage-develop graph gd"]),
        ),
        (
            "no generation",
            concat!(r#"{"indexState":[{"revision":"abc"}]}"#, "\n--- exit 0 ---"),
            Err("indexState entry 1 has no generation"),
        ),
        (
            "entry 2 no folder",
            concat!(r#"{"indexState":[{"generation":4},{"graph":"gz"}]}"#, "\n--- exit 0 ---"),
            Err("indexState entry 2 has no folder"),
        ),
        (
            "entry 3 no graph",
            concat!(
                r#"{"indexState":[{"generation":4},{"folder":"lineage-zone","graph":"gz"},"#,
                r#"{"folder":"lineage-develop"}]}"#,
                "\n--- exit 0 ---"
            ),
            Err("indexState entry 3 has no graph"),
        ),
        ("no indexState", concat!(r#"{"results":[]}"#, "\n--- exit 0 ---"), Err("no indexState list")),
        ("empty list", concat!(r#"{"indexState":[]}"#, "\n--- exit 0 ---"), Err("no indexState list")),
        ("not JSON", "Index: abc write 3\n--- exit 0 ---", Err("status answer is not JSON")),
    ];
    let mut failed = Vec::new();
    for (name, raw, want) in rows {
        let want = want.map(|pins| pins.into_iter().map(str::to_owned).collect::<Vec<_>>()).map_err(str::to_owned);
        if index_state_pins(raw) != want {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failing rows: {failed:?}");
}
