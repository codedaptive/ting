// codechi:test zut
use super::{watch_turned_off, WatchProbe};

#[test]
fn only_exact_one_turns_watching_off() {
    for (value, expected) in [(None, false), (Some("1"), true), (Some("true"), false), (Some("1 "), false)] {
        let env = value.into_iter().map(|v| ("CCTING_NO_WATCH".into(), v.into())).collect();
        assert_eq!(watch_turned_off(&WatchProbe { env: Some(env), is_wsl: None }), expected, "{value:?}");
    }
}
