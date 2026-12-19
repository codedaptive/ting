// codechi:test zut
use super::SessionStartQueued::{self, Copy, Layer, Nothing};

#[test]
fn session_start_queued_round_trips_the_wire_shapes() {
    for (answer, json) in [
        (Layer { root: "/r".into() }, r#"{"kind":"layer","root":"/r"}"#),
        (Copy { root: "/r".into(), source: "/s".into() }, r#"{"kind":"copy","root":"/r","source":"/s"}"#),
        (Nothing, r#"{"kind":"nothing"}"#),
    ] {
        assert_eq!(serde_json::to_string(&answer).unwrap(), json);
        assert_eq!(serde_json::from_str::<SessionStartQueued>(json).unwrap(), answer);
    }
}
