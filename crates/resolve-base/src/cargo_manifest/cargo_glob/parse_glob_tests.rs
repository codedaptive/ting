// codechi:test zit
use super::{parse_glob, GlobNode};

#[test]
fn cargo_glob_parser_merges_long_literal_runs() {
    // A 65536-unit literal must not create 65536 recursive evaluator calls.
    let node = parse_glob(&vec![97; 65536], &mut 0, 0, false, true).unwrap();
    assert!(
        matches!(node, GlobNode::Sequence(nodes) if matches!(&nodes[..], [GlobNode::Literal(text)] if text.len() == 65536))
    );
}
