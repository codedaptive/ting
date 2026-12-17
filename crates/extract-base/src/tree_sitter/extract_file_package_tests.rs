// codechi:test zit
use super::{test_support::*, LanguageHooks};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct Package;
impl LanguageHooks for Package {
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name")
            .map(|n| source.node_text(n).to_string())
    }
}
#[test]
fn only_the_first_package_is_used_and_it_wraps_declarations_before_it_too() {
    let result = run(
        "fn before() {} mod first {} mod second {} fn after() {}",
        &Config {
            packages: &["mod_item"],
            hooks: Box::new(Package),
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "before").qualified_name, "first::before");
    assert_eq!(named(&result, "after").qualified_name, "first::after");
    assert!(!result.nodes.iter().any(|n| n.name == "second"));
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "declarations/recovery_u2_namespaces.rs"]
mod recovery_u2_namespaces;
