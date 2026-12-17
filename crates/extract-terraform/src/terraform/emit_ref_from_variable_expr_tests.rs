// codechi:test rit
use super::emit_ref_from_variable_expr;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

fn names_of_first(source: &str) -> Vec<String> {
    with_first(source, "variable_expr", |var_expr| emit_ref_from_variable_expr(var_expr, &WalkSource::utf8(source)))
}

// fork __tests__/extraction.test.ts:13483
#[test]
fn built_in_heads_are_not_project_references() {
    let code = "
resource \"aws_instance\" \"x\" {
  count       = each.value
  name        = path.module
  workspace   = terraform.workspace
  self_ref    = self.id
  index_value = count.index
}
";
    let result = run("main.tf", code);
    let refs = ref_names(&result);
    for prefix in ["each.", "count.", "self.", "path.", "terraform."] {
        assert!(!refs.iter().any(|r| r.starts_with(prefix)), "{prefix} in {refs:?}");
    }
}

#[test]
fn indexes_and_splats_are_stepped_over_and_the_chain_ends_at_anything_else() {
    assert_eq!(names_of_first("x = aws_x.y[0].z\n"), ["aws_x.y"]);
    assert_eq!(names_of_first("x = aws_x.all[*].arn\n"), ["aws_x.all"]);
    assert_eq!(names_of_first("x = aws_x.legacy.*.id\n"), ["aws_x.legacy"]);
    assert_eq!(names_of_first("x = data.t[0].n\n"), ["data.t.n"]);
}

#[test]
fn a_plain_identifier_references_nothing() {
    assert!(names_of_first("x = name\n").is_empty());
}
