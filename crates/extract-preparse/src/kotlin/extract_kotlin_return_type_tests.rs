// codechi:test rit
//! Fork kotlin.ts:20-58 at 4fdda779, extractKotlinReturnType.

use super::extract_kotlin_return_type::extract_kotlin_return_type;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_return_type_is_the_class_after_the_parameters() {
    let source = "fun a(): Foo { return x }\nfun b(): Foo? = x\nfun Bar.c(): Baz { return y }\nfun d(): List<String> = l\nfun e(): Unit {}\nfun f(): Nothing = throw E()\nfun g() = 1\nfun h(): () -> Unit = {}\nfun i(x: Int) {}\n";
    let tree = parse_kotlin(source);
    let got: Vec<_> = nodes_of_kind(tree.root_node(), "function_declaration")
        .into_iter()
        .map(|f| extract_kotlin_return_type(f, &WalkSource::utf8(source)))
        .collect();
    let want: Vec<Option<String>> = [Some("Foo"), Some("Foo"), Some("Baz"), Some("List"), None, None, None, None, None]
        .into_iter()
        .map(|n| n.map(String::from))
        .collect();
    assert_eq!(got, want);
}
