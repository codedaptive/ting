// codechi:test zut
use super::base_owes_layer_synthesis::base_owes_layer_synthesis;

#[test]
fn changed_unheld_inputs_or_new_patterns_owe_synthesis() {
    let held = ["held.ts".to_owned()].into();
    let inputs = ["used.ts".to_owned()].into();
    for (paths, expected) in [
        (vec!["used.ts"], true),
        (vec!["held.ts"], false),
        (vec!["other.ts"], false),
        (vec![], false),
        (vec!["held.ts", "new.ts"], true),
    ] {
        let changed = paths.iter().copied().map(String::from).collect();
        let owed = base_owes_layer_synthesis(&held, &inputs, &changed, &|path| match path {
            "used.ts" => None,
            "other.ts" => Some("run()".into()),
            _ => Some("class New {}".into()),
        });
        assert_eq!(owed, expected, "{paths:?}");
    }
}
