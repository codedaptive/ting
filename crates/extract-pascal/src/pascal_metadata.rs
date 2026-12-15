//! Pascal's symbol metadata (`pascal.ts:29-76`). Text is read from the node's byte range of the source the walker
//! hands each hook.

use super::PascalExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::extract_base::tree_sitter::WalkSource;
use ::shared_model::Visibility;
use ::source_model::js::{is_word, js_trim_units};
use ::tree_sitter::Node;

impl MetadataHooks for PascalExtractor {
    /// The parameter list as written, then `: ` and the return `typeref`; absent when the routine has neither.
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let args = node.child_by_field_name("args");
        let return_type = typeref(node);
        let mut signature = match args {
            Some(args) => source.get(source.byte_range(args))?.to_string(),
            None => String::new(),
        };
        if let Some(return_type) = return_type {
            signature.push_str(": ");
            signature.push_str(source.get(source.byte_range(return_type))?);
        }
        (!signature.is_empty()).then_some(signature)
    }
    /// The first visibility keyword among the children of the nearest enclosing `declSection` that has one.
    fn visibility(&self, node: Node) -> Option<Visibility> {
        let mut current = node.parent();
        while let Some(section) = current {
            if section.kind() == "declSection" {
                let keyword = section.children(&mut section.walk()).find_map(|child| match child.kind() {
                    "kPublic" | "kPublished" => Some(Visibility::Public),
                    "kPrivate" => Some(Visibility::Private),
                    "kProtected" => Some(Visibility::Protected),
                    _ => None,
                });
                if keyword.is_some() {
                    return keyword;
                }
            }
            current = section.parent();
        }
        None
    }
    /// The fork marks no Pascal symbol exported, interface section or not.
    fn is_exported(&self, _node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(false)
    }
    /// A `class function` or `class procedure`: a `kClass` child.
    fn is_static(&self, node: Node) -> Option<bool> {
        Some(node.children(&mut node.walk()).any(|child| child.kind() == "kClass"))
    }
    fn is_const(&self, node: Node) -> bool {
        node.kind() == "declConst"
    }
    /// The bare class name of a function's return `typeref` (its first `identifier`, else the whole typeref), for
    /// the chained static-factory call (#750): JavaScript-trimmed, then kept only when it matches
    /// `/^[A-Za-z_]\w*$/` (ASCII `\w`). A procedure has no typeref and no return type.
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let typeref = typeref(node)?;
        let id = typeref.named_children(&mut typeref.walk()).find(|c| c.kind() == "identifier").unwrap_or(typeref);
        let units: Vec<u16> = source.get(source.byte_range(id))?.encode_utf16().collect();
        let name = js_trim_units(&units);
        let ascii = |unit: &u16| u8::try_from(*unit).ok();
        let (first, rest) = name.split_first()?;
        let starts = ascii(first).is_some_and(|b| b.is_ascii_alphabetic() || b == b'_');
        (starts && rest.iter().all(|unit| ascii(unit).is_some_and(is_word))).then(|| String::from_utf16_lossy(name))
    }
}

/// The routine's first named `typeref` child: its return type.
fn typeref(node: Node) -> Option<Node> {
    node.named_children(&mut node.walk()).find(|c| c.kind() == "typeref")
}
