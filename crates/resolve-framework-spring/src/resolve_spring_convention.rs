//! Spring's dependency-injection naming conventions (fork 4fdda779 src/resolution/frameworks/java.ts:137-211,
//! 531-539,753-761).

use resolve_visibility::framework_result;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

const SERVICE_DIRS: &[&str] = &["/service/", "/services/"];
const REPO_DIRS: &[&str] = &["/repository/", "/repositories/"];
const CONTROLLER_DIRS: &[&str] = &["/controller/", "/controllers/"];
const ENTITY_DIRS: &[&str] = &["/entity/", "/entities/", "/model/", "/models/", "/domain/"];
const COMPONENT_DIRS: &[&str] = &["/component/", "/components/", "/config/"];

const CLASS_KINDS: &[NodeKind] = &[NodeKind::Class];
const SERVICE_KINDS: &[NodeKind] = &[NodeKind::Class, NodeKind::Interface];

/// java.ts:186 `^[A-Z][a-zA-Z]+$`: an ASCII capital, then one or more ASCII letters.
fn is_entity_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_uppercase() && bytes[1..].iter().all(u8::is_ascii_alphabetic)
}

/// For a Java or Kotlin reference that is not `extends` or `implements`, the first convention whose name test holds
/// and whose `pick_by_name_and_kind` finds a target, in order: `*Service` (class or interface, 0.85), `*Repository`
/// (class or interface, 0.85), `*Controller` (class, 0.85), a capitalized letters-only name (class, 0.7),
/// `*Component` or `*Config` (class, 0.8), each preferring its folders. Other languages are excluded because a
/// Scala `extends ExtCustomer` in a project with a Java module was taken by the entity fallback, and inheritance
/// resolves through imports and name matching, not folders.
pub(crate) fn resolve_spring_convention(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if !matches!(r.language, Language::Java | Language::Kotlin)
        || matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements))
    {
        return None;
    }
    let name = r.reference_name.as_str();
    let patterns: [(bool, &[NodeKind], &[&str], f64); 5] = [
        (name.ends_with("Service"), SERVICE_KINDS, SERVICE_DIRS, 0.85),
        (name.ends_with("Repository"), SERVICE_KINDS, REPO_DIRS, 0.85),
        (name.ends_with("Controller"), CLASS_KINDS, CONTROLLER_DIRS, 0.85),
        (is_entity_name(name), CLASS_KINDS, ENTITY_DIRS, 0.7),
        (name.ends_with("Component") || name.ends_with("Config"), CLASS_KINDS, COMPONENT_DIRS, 0.8),
    ];
    patterns
        .into_iter()
        .filter(|(applies, _, _, _)| *applies)
        .find_map(|(_, kinds, dirs, confidence)| framework_result(r, ctx, kinds, dirs, confidence))
}
