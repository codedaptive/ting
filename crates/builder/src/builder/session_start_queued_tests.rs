// codechi:test zut
use super::SessionStartQueued::{self, ColdBuild, Layer, Nothing};

#[test]
fn session_start_queued_round_trips_the_wire_shapes() {
    for (answer, json) in [
        (Layer { root: "/r".into() }, r#"{"kind":"layer","root":"/r"}"#),
        (ColdBuild { root: "/r".into() }, r#"{"kind":"coldBuild","root":"/r"}"#),
        (Nothing, r#"{"kind":"nothing"}"#),
    ] {
        assert_eq!(serde_json::to_string(&answer).unwrap(), json);
        assert_eq!(serde_json::from_str::<SessionStartQueued>(json).unwrap(), answer);
    }
}
