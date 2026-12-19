use std::collections::BTreeSet;

use super::layer_synthesis_owed;

#[test]
fn changed_base_paths_open_synthesis_only_when_unheld_and_relevant() {
    let held = BTreeSet::from(["held.ts".into()]);
    let recorded = BTreeSet::from(["input.ts".into()]);
    for (path, text, expected) in [
        ("input.ts", Some(""), true),
        ("input.ts", None, true),
        ("new.ts", Some("class C {}"), true),
        ("new.ts", Some(""), false),
        ("held.ts", Some("class C {}"), false),
    ] {
        assert_eq!(layer_synthesis_owed(&held, &recorded, &[(path, text)]), expected, "{path}: {text:?}");
    }
}
