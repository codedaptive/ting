// codechi:test zut
//! Dart receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22877-22884.

use super::dart_receiver_matcher::dart_receiver_matcher;

#[test]
fn zut_dart_receiver_matcher() {
    for (receiver, line, expected) in [
        ("style", "factory ParsedPath.parse(String path, InternalStyle style) {", vec!["InternalStyle"]),
        ("lg", "var lg = Logger(name);", vec!["Logger"]),
        ("lg", "Logger lg = Logger(name);", vec!["Logger", "Logger"]),
        ("lg", "late Logger lg;", vec!["Logger"]),
        ("context", "Foo(p.Context context, int n)", vec!["Context"]),
        ("context", "final context = p.Context(style: s);", vec![]),
        ("lg", "var lg = _parse(path);", vec![]),
        ("style", "go(InternalStyle xstyle) { xstyle = Style(); }", vec![]),
    ] {
        assert_eq!(dart_receiver_matcher(receiver).unwrap()(line), expected, "{line}");
    }
}
