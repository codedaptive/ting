use crate::*;

#[test]
fn module_inputs_are_wired_meta_arguments_skipped_and_a_local_source_imported() {
    let code = "
module \"vpc\" {
  source     = \"./modules/vpc\"
  version    = \"1.0.0\"
  count      = 2
  depends_on = [aws_iam_role.net]
  cidr       = var.vpc_cidr
  name       = \"prod\"
}
";
    let result = run("main.tf", code);
    let refs = ref_names(&result);
    assert!(refs.contains(&"module.vpc:var.cidr"));
    assert!(refs.contains(&"module.vpc:var.name"));
    for meta in ["source", "version", "count", "depends_on"] {
        assert!(!refs.contains(&format!("module.vpc:var.{meta}").as_str()), "{meta}");
    }
    assert_eq!(reference(&result, "module.vpc:file").reference_kind, ReferenceKind::Edge(EdgeKind::Imports));
    assert!(refs.contains(&"var.vpc_cidr"));
    assert!(refs.contains(&"aws_iam_role.net"));
}

#[test]
fn registry_and_git_sources_import_no_file_but_inputs_are_still_wired() {
    let code = "
module \"s3\" {
  source  = \"terraform-aws-modules/s3-bucket/aws\"
  version = \"4.0.0\"
  bucket  = \"x\"
}
module \"net\" {
  source = \"git::https://example.com/net.git\"
  cidr   = \"10.0.0.0/16\"
}
";
    let result = run("main.tf", code);
    let refs = ref_names(&result);
    assert!(!refs.iter().any(|r| r.ends_with(":file")));
    assert!(refs.contains(&"module.s3:var.bucket"));
}

#[test]
fn the_file_import_sits_on_the_block_and_input_wiring_on_its_attribute_both_from_the_module() {
    let result = run("main.tf", "\n  module \"up\" {\n  source = \"../shared\"\n  size = 3\n}\n");
    let module_id = &qualified(&result, "module.up").id;
    let file = reference(&result, "module.up:file");
    assert_eq!((file.line, file.column, &file.from_node_id), (2, 2, module_id));
    let input = reference(&result, "module.up:var.size");
    assert_eq!((input.line, input.column), (4, 2));
    assert_eq!(input.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!(&input.from_node_id, module_id);
}

#[test]
fn wiring_follows_the_body_references_in_attribute_order() {
    let result = run("main.tf", "module \"m\" {\n  b = var.x\n  source = \"./m\"\n  a = 1\n}\n");
    assert_eq!(ref_names(&result), ["var.x", "module.m:var.b", "module.m:file", "module.m:var.a"]);
}

#[test]
fn each_value_is_positioned_on_its_element_and_comes_before_the_body_references() {
    let code = "module \"m\" {\n  x = var.a\n  providers = {\n    aws     = aws.east\n    aws.dns = aws\n  }\n}\n";
    let result = run("main.tf", code);
    assert_eq!(ref_names(&result), ["provider.aws.east", "provider.aws", "var.a", "module.m:var.x"]);
    let r = reference(&result, "provider.aws.east");
    assert_eq!((r.line, r.column), (4, 4));
    assert_eq!(r.from_node_id, qualified(&result, "module.m").id);
}

#[test]
fn a_dynamic_value_is_not_referenced() {
    let code = "module \"m\" {\n  providers = {\n    aws = var.on ? aws.a : aws.b\n  }\n}\n";
    assert!(run("main.tf", code).unresolved_references.is_empty());
}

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
    let mut providers: Vec<&str> =
        result.nodes.iter().filter(|n| n.kind == NodeKind::Namespace).map(|n| n.qualified_name.as_str()).collect();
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
