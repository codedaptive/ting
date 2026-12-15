use crate::*;

#[test]
fn declarations_use_terraform_addresses_and_only_inputs_and_outputs_are_exported() {
    let source =
        "resource \"t\" \"n\" {}\ndata t n {}\nvariable \"v\" {}\noutput \"o\" {}\nmodule \"m\" {}\nprovider \"p\" {}\n";
    let result = run("main.tf", source);
    for (address, name, kind, signature) in [
        ("t.n", "t.n", NodeKind::Class, "resource \"t\" \"n\""),
        ("data.t.n", "t.n", NodeKind::Class, "data \"t\" \"n\""),
        ("var.v", "v", NodeKind::Variable, "variable \"v\""),
        ("output.o", "o", NodeKind::Variable, "output \"o\""),
        ("module.m", "m", NodeKind::Module, "module \"m\""),
        ("provider.p", "p", NodeKind::Namespace, "provider \"p\""),
    ] {
        let node = qualified(&result, address);
        assert_eq!((node.name.as_str(), node.kind, node.signature.as_deref()), (name, kind, Some(signature)));
        assert_eq!(node.is_exported, Some(kind == NodeKind::Variable));
        assert_eq!(node.language, shared_model::Language::Terraform);
    }
}

#[test]
fn incomplete_or_empty_labels_and_unknown_blocks_declare_nothing() {
    for block in ["resource \"t\"", "resource \"\" \"n\"", "data \"t\" \"\"", "module", "variable \"\"", "dynamic \"x\""] {
        let result = run("main.tf", &format!("{block} {{}}\n"));
        assert!(result.nodes.iter().all(|n| n.kind == NodeKind::File), "{block}");
    }
}

#[test]
fn a_declared_block_is_contained_by_the_file_and_spans_the_block() {
    let result = run("main.tf", "\nresource \"t\" \"n\" {\n  a = 1\n}\n");
    let node = qualified(&result, "t.n");
    assert_eq!((node.start_line, node.end_line), (2, 4));
    assert!(result.edges.iter().any(|e| e.source == "file:main.tf" && e.target == node.id));
}

#[test]
fn a_provider_alias_that_is_empty_or_not_a_string_keeps_the_plain_name() {
    let result = run("main.tf", "provider \"a\" {\n  alias = \"\"\n}\nprovider \"b\" {\n  alias = var.x\n}\n");
    assert_eq!(qualified(&result, "provider.a").name, "a");
    assert_eq!(qualified(&result, "provider.b").name, "b");
}

#[test]
fn every_locals_attribute_is_its_own_constant_qualified_local_dot_key() {
    let code = "\nlocals {\n  prefix      = \"prod\"\n  full_name   = \"${local.prefix}-app\"\n  max_retries = 3\n}\n";
    let result = run("locals.tf", code);
    let mut names: Vec<&str> =
        result.nodes.iter().filter(|n| n.kind == NodeKind::Constant).map(|n| n.qualified_name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["local.full_name", "local.max_retries", "local.prefix"]);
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

#[test]
fn a_terraform_settings_block_declares_nothing() {
    let result = run("versions.tf", "\nterraform {\n  required_version = \">= 1.5\"\n}\n");
    assert_eq!(result.nodes.iter().filter(|n| n.kind != NodeKind::File).count(), 0);
}

#[test]
fn blocks_nested_in_a_declaring_block_are_not_symbols() {
    let code = "resource \"aws_instance\" \"x\" {\n  lifecycle {\n    prevent_destroy = true\n  }\n}\n";
    let result = run("main.tf", code);
    assert_eq!(result.nodes.iter().filter(|n| n.kind != NodeKind::File).count(), 1);
}
