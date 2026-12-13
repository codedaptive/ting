//! The structural declarations a body extracts (f2b04c92 tree-sitter.ts:7710-7736, isClassTypeNode 2689-2692).

use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

/// The kind a class, struct, union, enum or interface node in a body is extracted as: a class takes the hook's
/// classification, an interface the language's interface kind. A JS-family `class` node with no name is a class
/// expression and stays executable code. Aliases, fields and locals are not structures here.
pub(crate) fn body_structure_kind(ctx: &ExtractorContext, node: Node) -> Option<NodeKind> {
    let extractor = ctx.extractor;
    let kind = node.kind();
    let class_expression = kind == "class"
        && matches!(
            extractor.language(),
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts
        )
        && node.child_by_field_name("name").is_none();
    if extractor.class_types().contains(&kind) && !class_expression {
        return Some(extractor.hooks().classify_class(node));
    }
    [
        (extractor.struct_types(), NodeKind::Struct),
        (extractor.union_types(), NodeKind::Union),
        (extractor.enum_types(), NodeKind::Enum),
        (
            extractor.interface_types(),
            extractor.options().interface_kind.unwrap_or(NodeKind::Interface),
        ),
    ]
    .into_iter()
    .find_map(|(types, mapped)| types.contains(&kind).then_some(mapped))
}
