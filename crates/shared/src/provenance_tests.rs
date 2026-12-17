// codechi:test zut
//! `Provenance` text forms.

use super::Provenance;

#[test]
fn the_three_sources_round_trip() {
    let texts: Vec<&str> = Provenance::ALL.iter().map(|p| p.as_str()).collect();
    assert_eq!(texts, ["tree-sitter", "scip", "heuristic"]);
    assert_eq!(
        "tree-sitter".parse::<Provenance>(),
        Ok(Provenance::TreeSitter)
    );
}
