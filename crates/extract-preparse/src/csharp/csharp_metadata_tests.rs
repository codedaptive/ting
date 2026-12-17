// codechi:test rit
use super::CsharpExtractor;
use ::extract_base::tree_sitter::{MetadataHooks, WalkSource};
use ::shared::Visibility;

fn parse(source: &str) -> ::tree_sitter::Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("csharp").unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

fn nodes<'a>(root: ::tree_sitter::Node<'a>, kind: &str) -> Vec<::tree_sitter::Node<'a>> {
    let mut all = vec![root];
    let mut i = 0;
    while i < all.len() {
        let children: Vec<_> = all[i].children(&mut all[i].walk()).collect();
        all.splice(i + 1..i + 1, children);
        i += 1;
    }
    all.into_iter().filter(|node| node.kind() == kind).collect()
}

#[test]
fn zut_visibility_uses_modifiers_then_container() {
    let source = "class C { void A() {} public void B() {} private void D() {} protected void E() {} internal void F() {} } interface I { void G(); } namespace N { class H {} }";
    let tree = parse(source);
    let view = WalkSource::utf8(source);
    let methods = nodes(tree.root_node(), "method_declaration");
    let got: Vec<_> = methods.iter().map(|&n| CsharpExtractor.visibility_in(n, &view)).collect();
    assert_eq!(got, [Some(Visibility::Private), Some(Visibility::Public), Some(Visibility::Private), Some(Visibility::Protected), Some(Visibility::Internal), Some(Visibility::Public)]);
    let classes = nodes(tree.root_node(), "class_declaration");
    assert_eq!(CsharpExtractor.visibility_in(classes[0], &view), Some(Visibility::Internal));
    assert_eq!(CsharpExtractor.visibility_in(classes[1], &view), Some(Visibility::Internal));
    assert_eq!(CsharpExtractor.visibility_in(tree.root_node(), &view), Some(Visibility::Internal));
}

#[test]
fn zut_static_const_and_async_use_modifier_children() {
    let source = "class C { const int A = 1; static readonly int B = 2; readonly int D = 3; static int E = 4; async Task F() {} void G() {} }";
    let tree = parse(source);
    let view = WalkSource::utf8(source);
    let fields = nodes(tree.root_node(), "field_declaration");
    let constants: Vec<_> = fields.iter().map(|&n| CsharpExtractor.is_const_in(n, &view)).collect();
    assert_eq!(constants, [true, true, false, false]);
    let statics: Vec<_> = fields.iter().map(|&n| CsharpExtractor.is_static_in(n, &view)).collect();
    assert_eq!(statics, [Some(false), Some(true), Some(false), Some(true)]);
    let methods = nodes(tree.root_node(), "method_declaration");
    assert_eq!(CsharpExtractor.is_async_in(methods[0], &view), Some(true));
    assert_eq!(CsharpExtractor.is_async_in(methods[1], &view), Some(false));
}

#[test]
fn zut_return_type_normalizes_returns_field() {
    let source = "class C { Task<Foo> A() {} Ns.Foo? B() {} void D() {} int[] E() {} _Thing F() {} }";
    let tree = parse(source);
    let view = WalkSource::utf8(source);
    let methods = nodes(tree.root_node(), "method_declaration");
    let got: Vec<_> = methods.iter().map(|&n| CsharpExtractor.return_type(n, &view)).collect();
    assert_eq!(got, [Some("Task".to_string()), Some("Foo".to_string()), None, None, Some("_Thing".to_string())]);
    assert_eq!(CsharpExtractor.return_type(tree.root_node(), &view), None);
}
