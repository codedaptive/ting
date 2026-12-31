// codechi:test rit
//! `is_path_holder`: a holder whose last qualified segment is a dotted path.

use super::is_path_holder::is_path_holder;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_is_path_holder_reads_the_last_segment() {
    for (qualified_name, expected) in [
        ("App", false),
        ("App.utils", true),
        ("window.App", true),
        ("App.utils::fmt", false),
        ("init::$.event.special.swipe", true),
    ] {
        let n = node("n", NodeKind::Variable, "n", qualified_name, "a.js", Language::Javascript, 1);
        assert_eq!(is_path_holder(&n), expected, "{qualified_name}");
    }
}
