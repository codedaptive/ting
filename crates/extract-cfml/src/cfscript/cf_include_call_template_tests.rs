// codechi:test rit
//! The template a `cfinclude(…)` call names.

use super::cf_include_call_template;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_cf_include_call_template_reads_named_then_positional_templates() {
    for (source, expected) in [
        ("cfinclude(template=\"upper.cfm\");", Some("upper.cfm")),
        ("cfinclude(\"bare.cfm\");", Some("bare.cfm")),
        ("cfinclude(other=1, template='late.cfm');", Some("late.cfm")),
        ("cfinclude(template=variables.view);", None),
        ("cfinclude(\"#v#\");", None),
        ("cfinclude();", None),
    ] {
        let got = with_first(source, "call_expression", |n, s| cf_include_call_template(n, &WalkSource::utf8(s)));
        assert_eq!(got.as_deref(), expected, "{source}");
    }
}
