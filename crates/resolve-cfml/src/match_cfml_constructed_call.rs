//! `match_cfml_constructed_call`: a CFML call on a construction names a method of the component it makes.

use crate::cfml_component_path::resolve_cfml_component_path;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;
use std::collections::HashSet;

/// How many components a method lookup visits up a supertype chain (fork `cfmlMethodOf`, index.ts:4103).
const MAX_SUPERTYPE_VISITS: usize = 8;

/// A CFML call on a construction (fork `resolveCfmlConstructedCall`, index.ts:4079-4088): `None` when `r`'s name is not
/// one; `Some(answer)` when it is, encoded `a.b.Batch().init` (`createObject(…).init()`, `new a.b.Batch().init()`).
/// The answer is a method of that component or nothing: the component its path names when dotted
/// (`resolve_cfml_component_path`), else the one beside the calling file, else the only one so named; then its own
/// method by name without case, else one a supertype has, at 0.9 as an instance method.
pub(crate) fn match_cfml_constructed_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
    let (component, method) = constructed_call(&r.reference_name)?;
    Some(constructed_method(r, component, method, ctx))
}

/// The component and method of a call on a construction, `<component>().<method>` (fork `CFML_CONSTRUCTED_CALL`,
/// index.ts:107-108: a component of name characters, `$`, `.` and `-`, and a method of name characters and `$`).
fn constructed_call(name: &str) -> Option<(&str, &str)> {
    let (component, method) = name.split_once("().")?;
    let starts = |c: char| c.is_ascii_alphabetic() || c == '_' || c == '$';
    let word = |c: char| starts(c) || c.is_ascii_digit();
    let shaped = |text: &str, rest: &dyn Fn(char) -> bool| {
        let mut chars = text.chars();
        chars.next().is_some_and(starts) && chars.all(rest)
    };
    (shaped(component, &|c| word(c) || c == '.' || c == '-') && shaped(method, &word)).then_some((component, method))
}

/// The method a call on a construction of `component` reaches, or nothing.
fn constructed_method(r: &UnresolvedRef, component: &str, method: &str, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let class = if component.contains('.') {
        let path = UnresolvedRef {
            reference_name: component.to_string(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Instantiates),
            ..r.clone()
        };
        ctx.get_node_by_id(&resolve_cfml_component_path(&path, ctx)?.target_node_id)?
    } else {
        component_by_name(component, &r.file_path, ctx)?
    };
    let found = method_of(&class, &method.to_lowercase(), &mut HashSet::new(), ctx)?;
    Some(ResolvedRef::new(r, &found.id, 0.9, ResolvedBy::InstanceMethod))
}

/// The component a bare name reaches from `from_file`, the name matched case aside: the one in its directory, else the
/// only one so named (fork `cfmlComponentByName`, index.ts:4091-4099, `getNodesByLowerName`).
fn component_by_name(name: &str, from_file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut components: Vec<Node> = ctx
        .shared_nodes_by_lower_name(name)
        .iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Class | NodeKind::Interface)
                && matches!(n.language, Language::Cfml | Language::Cfscript)
        })
        .cloned()
        .collect();
    let dir_of = |p: &str| p.rfind('/').map_or(0, |i| i + 1);
    let from_dir = &from_file[..dir_of(from_file)];
    let mut beside = components.iter().filter(|n| n.file_path[..dir_of(&n.file_path)] == *from_dir);
    if let (Some(only), None) = (beside.next(), beside.next()) {
        return Some(only.clone());
    }
    (components.len() == 1).then(|| components.remove(0))
}

/// A component's method by its lowercased name: its own (named `<component>::<method>` and inside the component's
/// lines), else the first a supertype has, visiting at most `MAX_SUPERTYPE_VISITS` components (fork `cfmlMethodOf`,
/// index.ts:4102-4118).
fn method_of(class: &Node, lower_name: &str, seen: &mut HashSet<String>, ctx: &dyn ResolutionContext) -> Option<Node> {
    if seen.len() >= MAX_SUPERTYPE_VISITS || !seen.insert(class.id.clone()) {
        return None;
    }
    let qualified = format!("{}::{lower_name}", class.name.to_lowercase());
    let own = ctx.get_nodes_in_file(&class.file_path).into_iter().find(|n| {
        n.kind == NodeKind::Method
            && n.name.to_lowercase() == lower_name
            && n.qualified_name.to_lowercase() == qualified
            && n.start_line >= class.start_line
            && n.end_line <= class.end_line
    });
    own.or_else(|| {
        ctx.get_supertype_nodes(&class.id)
            .iter()
            .find_map(|supertype| method_of(supertype, lower_name, seen, ctx))
    })
}
