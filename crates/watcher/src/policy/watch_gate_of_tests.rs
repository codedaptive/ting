// codechi:test zut
use super::{watch_gate_of, WatchGate, WatchProbe};

#[test]
fn watch_gate_defaults_to_auto_and_preserves_invalid_values() {
    for (value, expected) in [
        (None, Ok(WatchGate::Auto)),
        (Some(""), Ok(WatchGate::Auto)),
        (Some("auto"), Ok(WatchGate::Auto)),
        (Some("filesystem"), Ok(WatchGate::Filesystem)),
        (Some("vcs"), Ok(WatchGate::Vcs)),
        (Some("VCS"), Err("VCS".into())),
        (Some(" auto "), Err(" auto ".into())),
    ] {
        let env = value.into_iter().map(|v| ("CCTING_WATCH".into(), v.into())).collect();
        assert_eq!(watch_gate_of(&WatchProbe { env: Some(env), is_wsl: None }), expected, "{value:?}");
    }
}
