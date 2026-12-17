// codechi:test rit
//! `template=` arguments, by any case, with literal values only.

use super::template_argument;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_template_argument_reads_a_literal_template_in_any_case() {
    let got = with_first("include template=\"y.cfm\";", "assignment_expression", |n, s| template_argument(n, &WalkSource::utf8(s)));
    assert_eq!(got.as_deref(), Some("y.cfm"));
    let got = with_first("cfinclude( TEMPLATE = 'f.cfm' );", "assignment_expression", |n, s| template_argument(n, &WalkSource::utf8(s)));
    assert_eq!(got.as_deref(), Some("f.cfm"));
}

#[test]
fn zut_template_argument_refuses_other_names_runtime_values_and_other_nodes() {
    assert_eq!(with_first("cfinclude(path=\"y.cfm\");", "assignment_expression", |n, s| template_argument(n, &WalkSource::utf8(s))), None);
    assert_eq!(with_first("cfinclude(template=variables.view);", "assignment_expression", |n, s| template_argument(n, &WalkSource::utf8(s))), None);
    assert_eq!(with_first("cfinclude(\"y.cfm\");", "string", |n, s| template_argument(n, &WalkSource::utf8(s))), None);
}
