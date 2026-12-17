// codechi:test zut
use super::line_switch;

#[test]
fn file_overrides_environment_and_session() {
    for (file, env, session, on) in [
        (None, None, "", false),
        (None, Some("true"), "", false),
        (None, Some("1"), "", true),
        (None, None, "a", true),
        (None, None, "a/b", false),
        (Some(false), Some("1"), "a", false),
        (Some(true), None, "", true),
    ] {
        assert_eq!(line_switch(file, env, session), on, "{file:?} {env:?} {session}");
    }
}
