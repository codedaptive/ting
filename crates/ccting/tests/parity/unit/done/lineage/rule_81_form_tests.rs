// codechi:test zut
use crate::done::lineage::rule_81_form;

const GOOD: &str = "levels lineage-develop lineage-l7 pass the ceiling of 8: set branch.<branch>.ccvcslibParent \
    nearer the trunk or raise LINEAGE_LEVEL_CEILING in crates/shared/src/lineage/lineage_level_ceiling.rs";
const LACKING: &str = "levels lineage-develop pass the ceiling of 8: set branch.<branch>.ccvcslibParent \
    nearer the trunk or raise the constant in crates/shared/src/lineage/lineage_level_ceiling.rs";
const NO_EIGHT: &str = "levels lineage-develop lineage-l7 lineage-l18 pass the ceiling of 9: set \
    branch.<branch>.ccvcslibParent nearer the trunk or raise LINEAGE_LEVEL_CEILING in \
    crates/shared/src/lineage/lineage_level_ceiling.rs";

#[test]
fn zut_rule_81_form() {
    let json = |message: &str, exit: &str| format!("{{\"message\":\"{message}\"}}\n--- exit {exit} ---\n");
    let guidance = json(GOOD, "1");
    let status = json(GOOD, "0");
    let text_with = |line: &str| format!("{GOOD}\n{line}\n--- exit 1 ---\n");
    for (command, raw, error) in [
        ("query", guidance.clone(), None),
        ("callers", guidance.clone(), None),
        ("explore", format!("{GOOD}\n--- stderr ---\nwarning\n--- exit 1 ---\n"), None),
        ("explore", text_with("Index: abc write 1"), Some("stdout has state line Index: abc write 1")),
        ("explore", text_with("Folder: lineage-l7"), Some("stdout has state line Folder: lineage-l7")),
        ("explore", text_with("Stale: parity-lineage/Level0.swift"),
            Some("stdout has state line Stale: parity-lineage/Level0.swift")),
        ("explore", format!("{GOOD}\n--- exit 0 ---\n"), Some("exit 0, want 1")),
        ("explore", " \n--- exit 1 ---\n".into(), Some("stdout is empty")),
        ("explore", "reduce the depth\n--- exit 1 ---\n".into(),
            Some("message lacks lineage-develop, lineage-l7, 8, ccvcslibParent, LINEAGE_LEVEL_CEILING, \
                crates/shared/src/lineage/lineage_level_ceiling.rs")),
        ("status", status.clone(), None),
        ("call-status", status.clone(), None),
        ("call-status", guidance.clone(), Some("exit 1, want 0")),
        ("call-status", json(GOOD, "75"), Some("exit 75, want 0")),
        ("call-search", guidance.clone(), None),
        ("call-search", status.clone(), Some("exit 0, want 1")),
        ("call-search", format!("{{\"message\":\"{GOOD}\"}}\n"), Some("no exit line")),
        ("call-search", "{\"results\":[]}\n--- exit 1 ---\n".into(), Some("keys [results], want only message")),
        ("query", json(LACKING, "1"), Some("message lacks lineage-l7, LINEAGE_LEVEL_CEILING")),
        ("query", json(NO_EIGHT, "1"), Some("message lacks 8")),
        ("query", json(&GOOD.replace("ceiling of 8", "ceiling is eight"), "1"), None),
        ("query", json(&GOOD.replace("ceiling of 8", "ceiling of 18"), "1"), Some("message lacks 8")),
        ("query", json(&GOOD.replace("ceiling of 8", "ceiling at the 8th"), "1"), Some("message lacks 8")),
        ("query", json(&GOOD.replace("ceiling of 8", "ceiling of eighteen"), "1"), Some("message lacks 8")),
        ("prompt-hook", "--- exit 0 ---\n".into(), None),
        ("prompt-hook", status.clone(), Some("stdout is not empty")),
        ("prompt-hook", "--- exit 1 ---\n".into(), Some("exit 1, want 0")),
        ("status", guidance.clone(), Some("exit 1, want 0")),
        ("query", "{\"results\":[],\"indexState\":[{}]}\n--- exit 0 ---\n".into(), Some("exit 0, want 1")),
        ("query", "{}\n{}\n--- exit 1 ---\n".into(), Some("stdout is not one JSON object")),
        ("query", "[]\n--- exit 1 ---\n".into(), Some("stdout is not one JSON object")),
        ("query", "{\"message\":9}\n--- exit 1 ---\n".into(), Some("message is not a string")),
        ("status", format!("{{\"indexState\":[],\"message\":\"{GOOD}\"}}\n--- exit 0 ---\n"),
            Some("keys [indexState, message], want only message")),
        ("status", "{}\n--- exit 0 ---\n".into(), Some("keys [], want only message")),
        ("query", format!("{{\"message\":\"{GOOD}\"}}\n"), Some("no exit line")),
    ] {
        assert_eq!(
            rule_81_form(command, &raw, &["lineage-develop", "lineage-l7"]).err().as_deref(),
            error,
            "{command}: {raw}"
        );
    }
}
