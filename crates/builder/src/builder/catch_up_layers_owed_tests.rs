// codechi:test zut
use super::catch_up_layers_owed::catch_up_layers_owed;

#[test]
fn catch_up_layers_owed_only_on_successful_settlement() {
    for (name, stopped, ok, expected) in [
        ("deadline ok", true, true, false),
        ("deadline error", true, false, false),
        ("settle ok", false, true, true),
        ("settle error", false, false, false),
    ] {
        assert_eq!(catch_up_layers_owed(stopped, ok), expected, "{name}");
    }
}
