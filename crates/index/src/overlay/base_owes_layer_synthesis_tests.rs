// codechi:test zut
use std::cell::RefCell;

use super::base_owes_layer_synthesis::base_owes_layer_synthesis;

#[test]
fn changed_unheld_inputs_or_new_patterns_owe_synthesis() {
    let held = ["held.ts".to_owned()].into();
    let inputs = ["used.ts".to_owned()].into();
    for (paths, expected, expected_reads) in [
        (vec!["used.ts"], true, vec![]),
        (vec!["held.ts"], false, vec![]),
        (vec!["other.ts"], false, vec!["other.ts"]),
        (vec![], false, vec![]),
        (vec!["held.ts", "new.ts"], true, vec!["new.ts"]),
        (vec!["held.ts", "used.ts", "new.ts"], true, vec!["new.ts"]),
    ] {
        let changed = paths.iter().copied().map(String::from).collect();
        let reads = RefCell::new(Vec::new());
        let owed = base_owes_layer_synthesis(&held, &inputs, &changed, &|path| {
            reads.borrow_mut().push(path.to_owned());
            match path {
                "used.ts" => None,
                "other.ts" => Some("run()".into()),
                _ => Some("class New {}".into()),
            }
        });
        assert_eq!(owed, expected, "{paths:?}");
        assert_eq!(reads.into_inner(), expected_reads, "{paths:?}");
    }
}
