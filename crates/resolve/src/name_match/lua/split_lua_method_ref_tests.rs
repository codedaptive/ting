// codechi:test zut
//! A Lua or Luau member call's receiver and method. Expected values from fork name-matcher.ts:24400-24415.

use super::split_lua_method_ref::split_lua_method_ref;

#[test]
fn zut_split_lua_method_ref() {
    for (name, expected) in [
        ("ctx:Describe", Some(("ctx", "Describe", true))),
        ("self._re.OnClientEvent:Connect", Some(("self._re.OnClientEvent", "Connect", true))),
        ("fs.readFileSync", Some(("fs", "readFileSync", true))),
        ("Logger::log", Some(("Logger", "log", false))),
        ("a:b:c", None),
        ("a:", None),
        (":b", None),
        ("a-b:c", None),
    ] {
        assert_eq!(split_lua_method_ref(name), expected, "{name}");
    }
}
