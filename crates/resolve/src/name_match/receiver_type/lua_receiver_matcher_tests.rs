// codechi:test zut
//! Lua and Luau receiver declarations, before type normalization. Expected values from fork
//! name-matcher.ts:22893-22908.

use super::lua_receiver_matcher::lua_receiver_matcher;

#[test]
fn zut_lua_receiver_matcher() {
    for (receiver, line, expected) in [
        ("ctx", "return function(ctx: Test.TestContext)", vec!["Test.TestContext"]),
        ("lg", "lg:Log()", vec![]),
        ("lg", "local lg = Logger.new()", vec!["Logger"]),
        ("lg", "local lg = Logger(opts)", vec!["Logger"]),
        ("lg", "local lg: Logger", vec!["Logger"]),
        ("x", "x:Foo \"s\"", vec![]),
        ("x", "x:Foo { a = 1 }", vec![]),
        ("x", "x:Foo [[s]]", vec![]),
        ("lg", "lg:Log(); local lg: Logger", vec!["Logger"]),
        ("lg", "local lgx: Logger", vec![]),
        ("lg", "local lg: logger", vec![]),
    ] {
        assert_eq!(lua_receiver_matcher(receiver).unwrap()(line), expected, "{line}");
    }
}
