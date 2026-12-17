// codechi:test zut
//! PHP receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22885-22891.

use super::php_receiver_matcher::php_receiver_matcher;

#[test]
fn zut_php_receiver_matcher() {
    let read = php_receiver_matcher("lg").unwrap();
    for (line, expected) in [
        ("$lg = new Logger();", vec!["Logger"]),
        ("$lg = new \\App\\Log\\Logger($x);", vec!["\\App\\Log\\Logger"]),
        ("$xlg = new Logger();", vec!["Logger"]),
        ("function use(Logger $lg) {", vec!["Logger"]),
        ("function use(?Logger $lg, $b) {", vec!["Logger"]),
        ("function use(\\App\\Logger &$lg) {", vec!["App\\Logger"]),
        ("} catch (LogException $lg) {", vec!["LogException"]),
        ("function use(Logger $lgx) {", vec![]),
        ("function use($lg) {", vec![]),
        ("$lg = make();", vec![]),
        ("Logger $lg = new Other();", vec!["Other", "Logger"]),
    ] {
        assert_eq!(read(line), expected, "{line}");
    }
}
