// codechi:test zut
use super::swift_argument_labels::swift_argument_labels;

#[test]
fn a_label_or_an_underscore_per_argument() {
    assert_eq!(
        swift_argument_labels("on: db, 3, limit: f(a: 1)"),
        ["on", "_", "limit"]
    );
}

#[test]
fn a_path_with_colons_is_no_label_and_no_arguments_give_none() {
    assert_eq!(swift_argument_labels("Kit::x"), ["_"]);
    assert!(swift_argument_labels(" ").is_empty());
}
