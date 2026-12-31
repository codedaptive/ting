// codechi:test zut
use super::hub_label;
#[test]
fn first_nonempty_name_is_shortened() {
    assert_eq!(
        hub_label(
            &[
                String::new(),
                "Concept: Cache lookup with a long description".into()
            ],
            "src/"
        ),
        "Cache lookup"
    );
}
#[test]
fn no_names_uses_fallback() {
    assert_eq!(hub_label(&[String::new()], "src/"), "src/");
}
