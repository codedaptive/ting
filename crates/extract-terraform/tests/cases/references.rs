use crate::*;

#[test]
fn moved_import_and_removed_blocks_reference_resource_addresses_from_the_file() {
    let code = "
resource \"aws_instance\" \"new\" {}
moved {
  from = aws_instance.old
  to   = aws_instance.new
}
import {
  to = aws_s3_bucket.b
  id = \"bucket-name\"
}
removed {
  from = module.legacy.aws_iam_role.r
}
";
    let result = run("main.tf", code);
    let names = ref_names(&result);
    for name in ["aws_instance.old", "aws_instance.new", "aws_s3_bucket.b", "module.legacy"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    assert!(!names.iter().any(|n| n.contains(':')));
    let file = result.nodes.iter().find(|n| n.kind == NodeKind::File).expect("file node");
    for r in result.unresolved_references.iter().filter(|r| r.reference_name == "aws_instance.old") {
        assert_eq!(r.from_node_id, file.id);
    }
    assert_eq!(result.nodes.iter().filter(|n| n.kind != NodeKind::File).count(), 1);
}

#[test]
fn check_assert_conditions_are_referenced_and_check_scoped_data_blocks_are_indexed() {
    let code = "
check \"health\" {
  data \"http\" \"ping\" {
    url = var.endpoint
  }
  assert {
    condition     = data.http.ping.status_code == 200 && var.strict
    error_message = \"unhealthy\"
  }
}
";
    let result = run("checks.tf", code);
    let names = ref_names(&result);
    for name in ["data.http.ping", "var.strict", "var.endpoint"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    qualified(&result, "data.http.ping");
    assert_eq!(reference(&result, "var.strict").from_node_id, "file:checks.tf");
}

#[test]
fn a_tfvars_assignment_references_its_variable_from_the_file_node_at_the_attribute() {
    let result = run("env/prod.tfvars", "\nregion = \"us-east-1\"\n");
    let r = reference(&result, "var.region");
    assert_eq!(r.from_node_id, "file:env/prod.tfvars");
    assert_eq!((r.line, r.column), (2, 0));
}

#[test]
fn a_tfvars_value_is_not_walked_for_references() {
    let result = run("terraform.tfvars", "region = var.other\n");
    assert_eq!(ref_names(&result), ["var.region"]);
}

#[test]
fn a_nested_tfvars_attribute_sets_no_variable() {
    let result = run("terraform.tfvars", "settings = {\n  size = 3\n}\nblk {\n  inner = 1\n}\n");
    assert_eq!(ref_names(&result), ["var.settings"]);
}

#[test]
fn a_top_level_attribute_outside_tfvars_references_nothing() {
    assert!(run("main.tf", "region = \"us-east-1\"\n").unresolved_references.is_empty());
}

#[test]
fn body_references_come_in_breadth_first_order_across_attributes_and_nested_blocks() {
    // The nested block's attribute is a level deeper than the second attribute, so the fork's queue reaches it last.
    let code = "resource \"t\" \"n\" {\n  inner {\n    a = var.nested\n  }\n  b = var.top\n}\n";
    assert_eq!(ref_names(&run("main.tf", code)), ["var.top", "var.nested"]);
}

#[test]
fn references_in_a_declaring_block_come_from_its_node_on_their_variable_expression() {
    let result = run("main.tf", "output \"o\" {\n  value = [var.a]\n}\n");
    let r = reference(&result, "var.a");
    assert_eq!(r.from_node_id, qualified(&result, "output.o").id);
    assert_eq!((r.line, r.column), (2, 11));
}

#[test]
fn a_column_counts_utf16_units() {
    let result = run("main.tf", "output \"o\" {\n  value = \"\u{e9}\u{1F600}${var.a}\"\n}\n");
    assert_eq!(reference(&result, "var.a").column, 16);
}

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
