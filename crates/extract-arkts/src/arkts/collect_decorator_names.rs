//! A declaration's decorator names, fork 4fdda779 src/extraction/languages/arkts.ts:39-95 (collectDecoratorNames).

use extract_base_positions::WalkSource;
use ::tree_sitter::Node;

/// The names of the `decorator` children of `node` (`@Entry @Component struct X`, `@State count`), preceded by those
/// of the unbroken run of `decorator` siblings right before it (`@Builder` before a method in a struct body,
/// `@Component` before `export struct X`). The sibling is found by start offset, as the fork does.
pub(crate) fn collect_decorator_names(node: Node, source: &WalkSource<'_>) -> Vec<String> {
    let mut names: Vec<String> = node
        .named_children(&mut node.walk())
        .filter(|child| child.kind() == "decorator")
        .filter_map(|child| decorator_name(child, source))
        .collect();
    let Some(parent) = node.parent() else {
        return names;
    };
    let siblings: Vec<Node> = parent.named_children(&mut parent.walk()).collect();
    let at = siblings.iter().position(|sibling| sibling.start_byte() == node.start_byte()).unwrap_or(0);
    let preceding = siblings[..at].iter().rev().take_while(|sibling| sibling.kind() == "decorator");
    let mut before: Vec<String> = preceding.filter_map(|sibling| decorator_name(*sibling, source)).collect();
    before.reverse();
    before.append(&mut names);
    before
}

/// The decorator's first identifier, or the callee of its first call with an identifier callee
/// (`@StorageLink('theme')`, `@Extend(Text)`).
fn decorator_name(decorator: Node, source: &WalkSource<'_>) -> Option<String> {
    decorator.named_children(&mut decorator.walk()).find_map(|child| match child.kind() {
        "identifier" => Some(source.node_text(child).to_string()),
        "call_expression" => child
            .child_by_field_name("function")
            .filter(|callee| callee.kind() == "identifier")
            .map(|callee| source.node_text(callee).to_string()),
        _ => None,
    })
}
