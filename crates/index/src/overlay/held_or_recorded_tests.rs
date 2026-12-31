// codechi:test zut
use super::held_or_recorded::held_or_recorded;

#[test]
fn recorded_and_present_held_paths_form_a_sorted_union() {
    for (name, recorded, held, present, expected) in [
        ("absent recorded", vec!["a"], vec!["a"], vec![], vec!["a"]),
        ("held on disk", vec![], vec!["b"], vec!["b"], vec!["b"]),
        ("held absent", vec![], vec!["c"], vec![], vec![]),
        ("sorted unique", vec!["c", "b", "b"], vec!["b", "a"], vec!["a", "b"], vec!["a", "b", "c"]),
    ] {
        let actual = held_or_recorded(
            recorded.into_iter().map(String::from).collect(),
            &held.into_iter().map(String::from).collect(),
            &|p| present.contains(&p),
        );
        assert_eq!(actual, expected, "{name}");
    }
}
