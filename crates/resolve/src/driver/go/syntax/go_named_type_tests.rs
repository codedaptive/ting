// codechi:test zut
use super::go_named_type;

#[test]
fn drops_pointer_and_type_arguments_and_refuses_literals() {
    // Fork name-matcher.ts:3270-3280.
    let rows = [
        ("*types.ID", Some("types.ID")),
        ("sets.Set[string]", Some("sets.Set")),
        ("  T  ", Some("T")),
        ("pkg . T", Some("pkg.T")),
        ("[]T", None),
        ("map[K]V", None),
        ("...T", None),
        ("chan int", None),
        ("func()", None),
    ];
    for (written, want) in rows {
        assert_eq!(go_named_type(written).as_deref(), want, "{written:?}");
    }
}
