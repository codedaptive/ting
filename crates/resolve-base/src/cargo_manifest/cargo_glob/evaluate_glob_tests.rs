// codechi:test zit
use super::{evaluate_glob, GlobNode, GlobState};

#[test]
fn cargo_glob_evaluator_consumes_surrogates_as_individual_units() {
    // Oracle: ?x does not match 🙂x; ??x does.
    let path: Vec<_> = "🙂x".encode_utf16().collect();
    let result = evaluate_glob(
        &GlobNode::Any {
            slash: false,
            dot: false,
        },
        &path,
        GlobState {
            position: 0,
            captures: vec![],
        },
    );
    assert_eq!(result[0].position, 1);
}
