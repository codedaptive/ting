// codechi:test zut
use super::test_support::*;
use ::shared::NodeKind;

#[test]
fn variables_and_outputs_are_exported_and_the_other_blocks_are_not() {
    let code = "variable \"v\" {}\noutput \"o\" {}\nresource \"t\" \"n\" {}\nmodule \"m\" {}\nprovider \"p\" {}\n";
    let result = run("main.tf", code);
    for (qualified_name, exported) in
        [("var.v", true), ("output.o", true), ("t.n", false), ("module.m", false), ("provider.p", false)]
    {
        assert_eq!(qualified(&result, qualified_name).is_exported, Some(exported), "{qualified_name}");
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
fn an_unknown_block_lets_the_walker_reach_declaring_blocks_inside_it() {
    let result = run("main.tf", "wrapper {\n  variable \"inner\" {}\n}\n");
    assert_eq!(qualified(&result, "var.inner").kind, NodeKind::Variable);
}

#[test]
fn a_provider_alias_that_is_empty_or_not_a_string_keeps_the_plain_name() {
    let result = run("main.tf", "provider \"a\" {\n  alias = \"\"\n}\nprovider \"b\" {\n  alias = var.x\n}\n");
    assert_eq!(qualified(&result, "provider.a").name, "a");
    assert_eq!(qualified(&result, "provider.b").name, "b");
}
