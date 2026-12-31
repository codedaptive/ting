// codechi:test zut
use super::test_support::*;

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
