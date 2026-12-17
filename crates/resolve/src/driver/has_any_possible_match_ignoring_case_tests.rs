// codechi:test rit
//! The case-insensitive name pre-filter (fork index.ts:1362-1373): the name, or a `::`, `->` or `.` part of it, must
//! exist as a node name, ASCII case aside.

use super::has_any_possible_match_ignoring_case::has_any_possible_match_ignoring_case;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_name_or_a_part_of_it_passes_case_aside() {
    let n = |name: &str| node(name, NodeKind::Function, name, name, "a.php", Language::Php, 1);
    let ctx = context_of(vec![n("FormatPrice"), n("SWP_NOSIZE"), n("render"), n("b")]);
    let rows = [
        ("formatprice", true),
        ("win32.swp_nosize", true),
        ("obj->Render", true),
        ("a::B", true),
        ("nothing", false),
        ("", false),
    ];
    for (name, expected) in rows {
        assert_eq!(has_any_possible_match_ignoring_case(name, &ctx), expected, "{name}");
    }
}
