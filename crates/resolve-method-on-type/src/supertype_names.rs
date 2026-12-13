//! `supertype_names`: what a type name extends or conforms to, by name (fork context `getSupertypes`).

use ::resolve_base::context::ResolutionContext;
use resolve_swift_calls::swift_extended_conformances;
use resolve_swift_paths::SwiftMemo;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The kinds that declare supertypes (fork `SUPERTYPE_BEARING_KINDS`), and a Scala `object` (a `Module`), which can
/// inherit members though it cannot be a parent (index.ts:1120-1122).
fn bears_supertypes(n: &Node) -> bool {
    matches!(
        n.kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Interface
            | NodeKind::Trait
            | NodeKind::Protocol
            | NodeKind::Enum
    ) || (n.language == Language::Scala && n.kind == NodeKind::Module)
}

/// The simple names of the supertypes of every `language` type node named `type_name`, first seen first: the targets
/// of each node's resolved `extends`/`implements` edges, and for Swift the conformances a declaration names to types the
/// project only extends (`swift_extended_conformances`), as the fork's context builds `getSupertypes`
/// (index.ts:1106-1145). Matching by name joins a type with the conformances its extensions declare
/// (`KF.Builder: KFOptionSetter`). The type's own name is never one of them. The answer is kept in `swift.supertypes`
/// under `"{language} {type_name}"` and reused while the context's `supertype_generation` is the one it was computed
/// under.
pub fn supertype_names(
    type_name: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Vec<String> {
    let key = format!("{language} {type_name}");
    let generation = ctx.supertype_generation();
    if let Some((held, names)) = swift.supertypes.get(&key) {
        if held == generation {
            return names;
        }
    }
    let mut names: Vec<String> = Vec::new();
    let mut add = |name: String| {
        if !name.is_empty() && name != type_name && !names.contains(&name) {
            names.push(name);
        }
    };
    for tn in ctx.get_nodes_by_name(type_name) {
        if tn.language != language || !bears_supertypes(&tn) {
            continue;
        }
        for s in ctx.get_supertype_nodes(&tn.id) {
            add(s.name);
        }
        if language == Language::Swift {
            for name in swift_extended_conformances(&tn, ctx, swift) {
                add(name);
            }
        }
    }
    swift.supertypes.put(key, (generation, names)).1
}
