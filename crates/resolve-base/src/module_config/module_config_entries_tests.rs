// codechi:test zut
use super::ModuleConfigEntries;

#[test]
fn zut_entries_filled_out_of_order_yield_sorted_keys() {
    let mut entries = ModuleConfigEntries::new();
    for key in [
        "tsconfig.json",
        "../shared/base.json",
        "jsconfig.json",
        "a/tsconfig.json",
    ] {
        entries.insert(key.to_string(), "absent".to_string());
    }
    assert_eq!(
        entries.keys().collect::<Vec<_>>(),
        [
            "../shared/base.json",
            "a/tsconfig.json",
            "jsconfig.json",
            "tsconfig.json"
        ]
    );
}
