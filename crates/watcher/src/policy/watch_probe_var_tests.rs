// codechi:test zut
use super::WatchProbe;

#[test]
fn var_reads_only_the_supplied_environment() {
    let probe = WatchProbe {
        env: Some([("KEY".into(), "value".into()), ("EMPTY".into(), String::new())].into()),
        is_wsl: None,
    };
    for (key, expected) in [("KEY", Some("value")), ("EMPTY", Some("")), ("PATH", None)] {
        assert_eq!(probe.var(key).as_deref(), expected, "{key}");
    }
}
