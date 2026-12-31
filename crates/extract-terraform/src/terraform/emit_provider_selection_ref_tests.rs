// codechi:test zut
use super::test_support::*;
use ::shared::NodeKind;

// fork __tests__/extraction.test.ts:13404
#[test]
fn aliased_providers_are_qualified_and_provider_selections_referenced() {
    let code = "
provider \"aws\" {
  region = \"us-east-1\"
}
provider \"aws\" {
  alias  = \"east\"
  region = \"us-east-2\"
}
resource \"aws_s3_bucket\" \"b\" {
  provider = aws.east
  bucket   = \"x\"
}
resource \"google_service_account\" \"sa\" {
  provider = google-beta
}
";
    let result = run("main.tf", code);
    let mut providers: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Namespace)
        .map(|n| n.qualified_name.as_str())
        .collect();
    providers.sort();
    assert_eq!(providers, ["provider.aws", "provider.aws.east"]);
    let names = ref_names(&result);
    assert!(names.contains(&"provider.aws.east"));
    assert!(names.contains(&"provider.google-beta"));
    assert!(!names.contains(&"aws.east"));
}

#[test]
fn an_aliased_provider_is_named_and_signed_with_its_alias() {
    let result = run("main.tf", "provider \"aws\" {\n  alias = \"east\"\n}\n");
    let p = qualified(&result, "provider.aws.east");
    assert_eq!(p.name, "aws.east");
    assert_eq!(p.signature.as_deref(), Some("provider \"aws\" alias=\"east\""));
}

#[test]
fn the_selection_is_positioned_on_its_attribute_and_comes_first_from_the_resource() {
    let result = run("main.tf", "data \"t\" \"n\" {\n  x = var.a\n  provider = aws.east\n}\n");
    assert_eq!(ref_names(&result), ["provider.aws.east", "var.a"]);
    let r = reference(&result, "provider.aws.east");
    assert_eq!((r.line, r.column), (3, 2));
    assert_eq!(r.from_node_id, qualified(&result, "data.t.n").id);
}

#[test]
fn a_dynamic_selection_is_neither_selected_nor_walked() {
    let result = run("main.tf", "resource \"t\" \"n\" {\n  provider = var.x.y\n}\n");
    assert!(result.unresolved_references.is_empty());
}

#[test]
fn a_module_provider_attribute_is_walked_as_an_expression() {
    let result = run("main.tf", "module \"m\" {\n  provider = aws.east\n}\n");
    assert!(ref_names(&result).contains(&"aws.east"));
}
