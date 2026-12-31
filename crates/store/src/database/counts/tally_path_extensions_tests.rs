use std::collections::BTreeMap;

use super::tally_path_extensions::tally_path_extensions;

#[test]
fn tally_path_extensions_groups_lowercase_suffixes() {
    for (paths, expected) in [
        (vec![".env", "dir.ts/noext", "end."], BTreeMap::new()),
        (vec!["one.TS", "two.d.ts", "dir/a.rs"], BTreeMap::from([("rs".into(), 1), ("ts".into(), 2)])),
    ] {
        assert_eq!(tally_path_extensions(paths.iter().copied()), expected, "{paths:?}");
    }
}
