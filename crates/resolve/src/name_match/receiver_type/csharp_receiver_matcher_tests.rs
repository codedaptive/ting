// codechi:test zut
//! C# receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22812-22818.

use super::csharp_receiver_matcher::csharp_receiver_matcher;

#[test]
fn zut_csharp_receiver_matcher() {
    for (receiver, line, expected) in [
        ("lg", "var lg = new Logger();", vec!["Logger"]),
        ("lg", "Logger lg = new Logger();", vec!["Logger", "Logger"]),
        ("names", "List<string> names = Load();", vec!["List"]),
        ("p", "public void Go(JProperty? p, int n)", vec!["JProperty"]),
        ("p", "foreach (JProperty p in props)", vec!["JProperty"]),
        ("year", "int year = 0;", vec!["int"]),
        ("s", "string s;", vec!["string"]),
        ("c", "foreach (char c in text)", vec!["char"]),
        ("lg", "var lg = Make();", vec![]),
        ("lg", "Logger xlg = new Logger();", vec![]),
    ] {
        assert_eq!(csharp_receiver_matcher(receiver).unwrap()(line), expected, "{line}");
    }
}
