use std::collections::BTreeSet;

use index_rebind::definition_delta;

fn pairs(list: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    list.iter().map(|(file, name)| (file.to_string(), name.to_string())).collect()
}

#[test]
fn the_delta_names_changed_file_bindings_once_in_sorted_order() {
    let before = pairs(&[
        ("a.rs", "keep"),
        ("b.rs", "moved"),
        ("a.rs", "collect"),
        ("gone.rs", "zeta"),
        ("gone.rs", "alpha"),
        ("other.rs", "alpha"),
    ]);
    let after = pairs(&[("a.rs", "keep"), ("a.rs", "moved"), ("a.rs", "collect"), ("b.rs", "collect")]);
    assert_eq!(definition_delta(&before, &after), ["alpha", "collect", "moved", "zeta"]);
}
