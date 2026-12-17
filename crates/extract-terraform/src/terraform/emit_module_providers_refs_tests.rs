// codechi:test zut
use super::test_support::*;

// fork __tests__/extraction.test.ts:13431
#[test]
fn a_module_providers_map_references_its_values_not_its_keys() {
    let code = "
module \"vpc\" {
  source    = \"./modules/vpc\"
  providers = {
    aws = aws.east
  }
}
";
    let names_result = run("main.tf", code);
    let names = ref_names(&names_result);
    assert!(names.contains(&"provider.aws.east"));
    assert!(!names.contains(&"provider.aws"));
    assert!(!names.contains(&"aws.east"));
    assert!(!names.contains(&"module.vpc:var.providers"));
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
