use resolve_base_glob_vm::{evaluate_glob, GlobNode, GlobState};

#[test]
fn a_nullable_repeat_stops_at_the_first_greedy_match() {
    let body = GlobNode::Alternate(vec![GlobNode::Literal(vec![]), GlobNode::Literal(vec![97])]);
    let pattern = GlobNode::Repeat { body: Box::new(body), minimum: 0, once: false };
    for (path, end) in [(&[97, 97, 98][..], 2), (&[], 0)] {
        let start = GlobState { position: 0, captures: vec![] };
        let matches = evaluate_glob(&pattern, path, start);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].position, end);
    }
}
