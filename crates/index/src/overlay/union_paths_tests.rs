// codechi:test zut
use std::collections::BTreeSet;

use super::union_paths::union_paths;

#[test]
fn union_paths_holds_each_recorded_and_held_path_once_in_order() {
    let rows: [(&str, Vec<&str>, Vec<&str>, Vec<&str>); 4] = [
        ("both", vec!["edit.rs", "both.rs"], vec!["both.rs", "reverted.rs"], vec!["both.rs", "edit.rs", "reverted.rs"]),
        ("held only", vec![], vec!["reverted.rs"], vec!["reverted.rs"]),
        ("recorded only", vec!["z.rs", "a.rs", "z.rs"], vec![], vec!["a.rs", "z.rs"]),
        ("none", vec![], vec![], vec![]),
    ];
    for (row, recorded, held, expected) in rows {
        let recorded: Vec<String> = recorded.into_iter().map(String::from).collect();
        let held: BTreeSet<String> = held.into_iter().map(String::from).collect();
        assert_eq!(union_paths(recorded, held), expected, "{row}");
    }
}
