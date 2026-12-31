// codechi:test rit
use super::provider_selection_from_expr;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

fn selection(source: &str) -> Option<String> {
    with_first(source, "expression", |expr| provider_selection_from_expr(expr, &WalkSource::utf8(source)))
}

#[test]
fn a_provider_name_or_a_name_and_alias_is_a_selection() {
    assert_eq!(selection("p = aws\n").as_deref(), Some("aws"));
    assert_eq!(selection("p = aws.east\n").as_deref(), Some("aws.east"));
    assert_eq!(selection("p = google-beta\n").as_deref(), Some("google-beta"));
}

#[test]
fn longer_chains_indexes_calls_conditionals_and_for_expressions_are_dynamic() {
    for source in [
        "p = var.x.y\n",
        "p = aws[0]\n",
        "p = aws.east[0]\n",
        "p = lookup(m, k)\n",
        "p = c ? aws.a : aws.b\n",
        "p = [for x in y : x]\n",
        "p = \"aws\"\n",
    ] {
        assert_eq!(selection(source), None, "{source}");
    }
}
