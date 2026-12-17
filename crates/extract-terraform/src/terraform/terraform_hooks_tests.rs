// codechi:test zut
use super::test_support::*;
use ::shared::NodeKind;
use ::shared::Severity;

// fork __tests__/extraction.test.ts:13214
#[test]
fn a_terraform_settings_block_declares_nothing() {
    let result = run("versions.tf", "\nterraform {\n  required_version = \">= 1.5\"\n}\n");
    assert_eq!(result.nodes.iter().filter(|n| n.kind != NodeKind::File).count(), 0);
}

// fork __tests__/extraction.test.ts:13225
#[test]
fn tfvars_top_level_attributes_reference_their_variables() {
    let result = run("terraform.tfvars", "\nregion      = \"us-east-1\"\nenvironment = \"prod\"\n");
    assert_eq!(result.errors.iter().filter(|e| e.severity == Severity::Error).count(), 0);
    assert_eq!(result.nodes.iter().filter(|n| n.kind != NodeKind::File).count(), 0);
    let refs = ref_names(&result);
    assert!(refs.contains(&"var.region"));
    assert!(refs.contains(&"var.environment"));
}

// fork __tests__/extraction.test.ts:13350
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

// fork __tests__/extraction.test.ts:13383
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
}

#[test]
fn assert_references_come_from_the_file_node() {
    let result = run("checks.tf", "check \"c\" {\n  assert {\n    condition = var.ok\n  }\n}\n");
    assert_eq!(reference(&result, "var.ok").from_node_id, "file:checks.tf");
}

#[test]
fn blocks_nested_in_a_declaring_block_are_not_symbols() {
    let code = "resource \"aws_instance\" \"x\" {\n  lifecycle {\n    prevent_destroy = true\n  }\n}\n";
    let result = run("main.tf", code);
    assert_eq!(result.nodes.iter().filter(|n| n.kind != NodeKind::File).count(), 1);
}
