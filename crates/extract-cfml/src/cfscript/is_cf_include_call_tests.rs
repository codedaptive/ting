// codechi:test rit
//! `cfinclude(…)` in any case is an include; other calls are not.

use super::is_cf_include_call;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_is_cf_include_call_matches_cfinclude_in_any_case_only() {
    for (source, expected) in [
        ("cfinclude(template=\"a.cfm\");", true),
        ("CFINCLUDE(\"a.cfm\");", true),
        ("include2(\"a.cfm\");", false),
        ("obj.cfinclude(\"a.cfm\");", false),
    ] {
        assert_eq!(with_first(source, "call_expression", |n, s| is_cf_include_call(n, &WalkSource::utf8(s))), expected, "{source}");
    }
}
