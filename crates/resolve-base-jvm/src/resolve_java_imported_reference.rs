//! `resolve_java_imported_reference`: a Java or Kotlin dotted reference through the type its file imports (fork
//! `resolveJavaImportedReference`, import-resolver.ts:4113-4172 at 4fdda779, its dotted-member half).

use super::pick_jvm_declaration::pick_jvm_declaration;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ImportMapping, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

/// Declarations a JVM import's path can step into, `p.Outer.Inner` (fork `JVM_IMPORT_TYPE_KINDS`, :4009).
const TYPE_KINDS: [NodeKind; 6] = [
    NodeKind::Class,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::Struct,
    NodeKind::Trait,
    NodeKind::TypeAlias,
];

/// `Foo.bar(…)` after `import com.example.Foo`, and `StringOutput.Quick.success(…)` through a nested type: the member
/// the path after an import's local name names on the imported type (0.9, by import). The import is read by
/// qualified name, so it binds the right one of several same-named classes, in Java or Kotlin whichever the
/// importing file is written in; several declarations under the name (Kotlin Multiplatform `expect` and `actual`s)
/// go to `pick_jvm_declaration`. An import whose type lacks the member is passed over for the next; `None` when no
/// import explains the reference.
///
/// Not ported from the fork's function: a bare imported name (`Foo`, `new Foo()`, a static import's `bar`), left to
/// name matching; the Kotlin file facade from Java (`UtilsKt.helper()`, :4148-4155); the declaration found by the
/// import's file path (`com/example/Foo.java` or `.kt`, :4157-4169); and `retargetSelfOverload`'s pick among a
/// member's overloads by argument count (:4142), so the first overload the index holds is taken.
pub fn resolve_java_imported_reference(
    r: &UnresolvedRef,
    imports: &[ImportMapping],
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    imports.iter().find_map(|imp| {
        let rest = r.reference_name.strip_prefix(imp.local_name.as_str())?.strip_prefix('.')?;
        let declarations: Vec<Node> = imported_declarations(&imp.source, ctx)
            .into_iter()
            .filter(|n| TYPE_KINDS.contains(&n.kind))
            .collect();
        let owner = match declarations.as_slice() {
            [] => return None,
            [only] => only,
            several => pick_jvm_declaration(several, r),
        };
        let target = imported_member(owner, &rest.split('.').collect::<Vec<_>>(), r, ctx)?;
        Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Import))
    })
}

/// The Java or Kotlin declarations an import's qualified name names (fork `jvmImportedDeclarations`, :4017-4026):
/// `p.Outer.Inner` is `p::Outer::Inner`, the package being some prefix of the name, tried longest first. Empty when no
/// project declaration has the name.
fn imported_declarations(fqn: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let parts: Vec<&str> = fqn.split('.').collect();
    (1..parts.len())
        .rev()
        .map(|i| {
            ctx.get_nodes_by_qualified_name(&format!("{}::{}", parts[..i].join("."), parts[i..].join("::")))
                .into_iter()
                .filter(|n| matches!(n.language, Language::Java | Language::Kotlin))
                .collect::<Vec<_>>()
        })
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

/// The member `steps` names through `owner` (fork `jvmImportedMember`, :4057-4100): each step but the last a nested
/// type in the owner's file, the last the member of that name in the same file. A call takes a method or function of
/// the name first, then a type, then whatever else holds it (a field, constant or enum entry called like a function);
/// any other reference the first member. `None` when a step names nothing the declaration has, like an inherited
/// member. Not ported: Kotlin's `INSTANCE` and `Companion` steps (:4072-4073), the constructor a Kotlin call of a
/// type runs (:4063-4067, so the type itself is taken), and a Kotlin extension declared beside the type (:4088-4094).
fn imported_member(owner: &Node, steps: &[&str], r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let (last, path) = steps.split_last()?;
    let mut current = owner.clone();
    for step in path {
        current = members_of(&current, step, ctx)
            .into_iter()
            .find(|n| TYPE_KINDS.contains(&n.kind))?;
    }
    let members = members_of(&current, last, ctx);
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return members.into_iter().next();
    }
    members
        .iter()
        .find(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function))
        .or_else(|| members.iter().find(|n| TYPE_KINDS.contains(&n.kind)))
        .or(members.first())
        .cloned()
}

/// The declarations named `<owner>::<name>` in the owner's own file.
fn members_of(owner: &Node, name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    ctx.get_nodes_by_qualified_name(&format!("{}::{name}", owner.qualified_name))
        .into_iter()
        .filter(|n| n.file_path == owner.file_path)
        .collect()
}
