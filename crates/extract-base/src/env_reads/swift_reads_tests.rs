// codechi:test zut
use super::swift_reads::swift_reads;

#[test]
fn swift_reads_cases() {
    for (text, expected) in [
        ("let p = ProcessInfo.processInfo; p.environment", true),
        (r"view.environment(\.x, v)", false),
        (r"let p = ProcessInfo(); view.environment (\.x, v)", false),
        (r##"#"\#(getenv("X"))"#"##, true),
    ] {
        assert_eq!(swift_reads(text), expected, "{text:?}");
    }
}
