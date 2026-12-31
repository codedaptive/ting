// codechi:test rit
use super::test_support::*;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

// fork __tests__/extraction.test.ts:13284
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

// fork __tests__/extraction.test.ts:13314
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
