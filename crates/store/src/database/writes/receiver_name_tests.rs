use super::receiver_name::receiver_name;

#[test]
fn ascii_receiver_pattern() {
    for (name, expected) in [
        ("util", true), ("_x", true), ("$y1", true), ("1a", false),
        ("a.b", false), ("a/b", false), ("é", false), ("", false),
    ] {
        assert_eq!(receiver_name(name), expected, "{name:?}");
    }
}
