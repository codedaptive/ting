//! `jvm_type_decls`: the project's JVM type declarations of one name.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::same_language_family;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The Java, Kotlin and Scala classes, interfaces, enums, structs and traits named `name` (fork `jvmTypeDecls` over
/// `JVM_DECLARED_TYPE_KINDS`, `name-matcher.ts:21486-21493`).
pub(crate) fn jvm_type_decls(name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut decls = ctx.get_nodes_by_name(name);
    decls.retain(|n| {
        matches!(
            n.kind,
            NodeKind::Class | NodeKind::Interface | NodeKind::Enum | NodeKind::Struct | NodeKind::Trait
        ) && same_language_family(n.language, Language::Java)
    });
    decls
}
