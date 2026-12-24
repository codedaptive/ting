// codechi:test zut
use crate::done::lineage::step_stage;

#[test]
fn zut_step_stage() {
    for (answer, expected) in [
        ("r/edit/edited/query", Some(("edit/edited", false))),
        ("r/edit/edited-fresh/callers-root", Some(("edit/edited", true))),
        ("r/missed-watch/after-restart-fresh/explore", Some(("missed-watch/after-restart", true))),
        ("a/b/c", None),
    ] {
        let expected = expected.map(|(stage, fresh)| (stage.to_owned(), fresh));
        assert_eq!(step_stage(answer), expected, "{answer}");
    }
}
