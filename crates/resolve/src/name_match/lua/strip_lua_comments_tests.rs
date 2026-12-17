// codechi:test zut
//! A Lua source without its comments. Expected values from fork name-matcher.ts:2644-2646.

use super::strip_lua_comments::strip_lua_comments;

#[test]
fn zut_strip_lua_comments() {
    for (case, text, expected) in [
        ("a line comment", "x = 1 -- note\ny = 2", "x = 1 \ny = 2"),
        ("a long comment keeps its line breaks", "a\n--[[ one\ntwo ]] b", "a\n\n b"),
        ("a levelled long comment holding `]]`", "--[==[ ]] x = y, ]==]z", "z"),
        ("an unclosed long comment", "a --[[ open\nb", "a \nb"),
        ("`--[x` is a line comment", "--[x comment\nz", "\nz"),
    ] {
        assert_eq!(strip_lua_comments(text), expected, "{case}");
    }
}
