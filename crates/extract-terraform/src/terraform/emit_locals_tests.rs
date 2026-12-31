// codechi:test zut
use super::test_support::*;
use ::shared::NodeKind;

// fork __tests__/extraction.test.ts:13198
#[test]
fn every_locals_attribute_is_its_own_constant_qualified_local_dot_key() {
    let code = "\nlocals {\n  prefix      = \"prod\"\n  full_name   = \"${local.prefix}-app\"\n  max_retries = 3\n}\n";
    let result = run("locals.tf", code);
    let mut names: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Constant)
        .map(|n| n.qualified_name.as_str())
        .collect();
    names.sort();
    assert_eq!(names, ["local.full_name", "local.max_retries", "local.prefix"]);
}

// fork __tests__/extraction.test.ts:13471
#[test]
fn locals_attribute_expressions_reference_local_dot_key() {
    let code = "\nlocals {\n  prefix = \"prod\"\n  name   = \"${local.prefix}-app\"\n}\n";
    assert!(ref_names(&run("locals.tf", code)).contains(&"local.prefix"));
}

#[test]
fn a_local_is_named_by_its_key_with_the_qualified_name_as_signature_and_its_references_come_from_it() {
    let result = run("locals.tf", "locals {\n  name = var.env\n}\n");
    let local = qualified(&result, "local.name");
    assert_eq!(local.name, "name");
    assert_eq!(local.signature.as_deref(), Some("local.name"));
    let r = reference(&result, "var.env");
    assert_eq!(r.from_node_id, local.id);
    assert_eq!((r.line, r.column), (2, 9));
}

#[test]
fn a_labelled_locals_block_is_not_a_locals_block() {
    let result = run("locals.tf", "locals \"x\" {\n  name = var.env\n}\n");
    assert!(result.nodes.iter().all(|n| n.kind != NodeKind::Constant));
}
