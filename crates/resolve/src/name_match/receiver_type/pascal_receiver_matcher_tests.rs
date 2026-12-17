// codechi:test zut
//! Pascal receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22914-22918
//! and :23603.

use super::pascal_receiver_matcher::pascal_receiver_matcher;

#[test]
fn zut_pascal_receiver_matcher() {
    let none: Vec<&str> = vec![];
    for (receiver, listed, line, expected) in [
        ("LSigner", false, "  LSigner: TSigner;", vec!["TSigner"]),
        ("lg", false, "procedure Run(const lg: TLogger);", vec!["TLogger"]),
        ("lg", false, "  lg := TLogger.Create;", vec!["TLogger"]),
        ("lg", false, "  lg := Classes.TList.Create(nil);", vec!["Classes.TList"]),
        ("LA", true, "  LA, LB: TKeySet;", vec!["TKeySet"]),
        ("LB", true, "  LA, LB: TKeySet;", vec!["TKeySet"]),
        ("LA", false, "  LA, LB: TKeySet;", none.clone()),
        ("lg", false, "  lg: tlogger;", none.clone()),
        ("lg", false, "  xlg: TLogger;", none.clone()),
        ("lg", false, "  lg := TLogger.CreateNew;", none.clone()),
    ] {
        assert_eq!(pascal_receiver_matcher(receiver, listed).unwrap()(line), expected, "{receiver} {listed} {line}");
    }
}
