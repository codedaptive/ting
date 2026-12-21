// codechi:test zut
use super::LayerState;

#[test]
fn layer_state_round_trips_each_wire_value() {
    for (state, wire) in [
        (LayerState::Queued, r#"{"state":"queued"}"#),
        (LayerState::Waiting { message: "m".into() }, r#"{"state":"waiting","message":"m"}"#),
        (LayerState::Running, r#"{"state":"running"}"#),
        (LayerState::Failed { message: "m".into() }, r#"{"state":"failed","message":"m"}"#),
        (LayerState::Built, r#"{"state":"built"}"#),
        (LayerState::OlderFormat, r#"{"state":"olderFormat"}"#),
    ] {
        assert_eq!(serde_json::to_string(&state).unwrap(), wire);
        assert_eq!(serde_json::from_str::<LayerState>(wire).unwrap(), state);
    }
}
