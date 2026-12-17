// codechi:test zit
use super::inherited_attrs;
use super::test_support::with_first;

#[test]
fn an_inherit_from_yields_its_attribute_list() {
    let source = "{ inherit (pkgs) stdenv writeShellScriptBin; }";
    with_first(source, "inherit_from", |node| {
        let attrs = inherited_attrs(node).map(|a| &source[a.byte_range()]);
        assert_eq!(attrs, Some("stdenv writeShellScriptBin"));
    });
}

#[test]
fn a_node_without_one_yields_none() {
    with_first("{ a = 1; }", "binding", |node| {
        assert_eq!(inherited_attrs(node), None);
    });
}
