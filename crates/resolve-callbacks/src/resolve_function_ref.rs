//! `resolve_function_ref`: resolve a function used as a value (a callback registration).

use resolve_import_scope::is_out_of_repo_binding;
use resolve_call_syntax::is_js_family;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

use resolve_go_qualifiers::{find_go_package_member, go_ref_qualification};
use resolve_go_memo::GoMemo;
use crate::go_member_function_ref::go_member_function_ref;
use crate::swift_implicit_self_methods::swift_implicit_self_methods;


mod members;
use members::{bare_function_only, by_position, qualified_member, go_package_function_ref};

/// Resolves a `function_ref` by exact name, function targets only (methods too outside `bare_function_only`
/// languages, classes too in Python), same language family, never the registering node itself (fork
/// `matchFunctionRef`, the language-neutral part). Only candidates lexically reachable from the reference count: a
/// function nested in another is in scope only in there. The same file wins (0.95 alone, 0.9 among overloads, the
/// first by position); across files only an unambiguous name resolves (0.8), and an unreachable namesake still makes
/// the name ambiguous. In Swift a bare name reaches a method only through implicit `self`: methods outside the type
/// around the reference are dropped (all of them in top-level code), and `None` if nothing is left; a same-file pool of
/// several methods and nothing else is an overload family and gives `None` too. `this.` members give `None` here:
/// `resolve_function_value` sends them to `this_member_fn_ref` first. A Go dotted name whose head the file imports
/// resolves only as that package's member (`go_package_function_ref`, fork name-matcher.ts:310); any other is a method
/// value through its receiver (`go_member_function_ref`, :330-347), which ends at the fork's unique-name fallback
/// (:384-392), and whose receiver with a `.` of its own goes to the field-chain matcher (`go_field_chain_call`, :331);
/// a Python dotted member goes to `match_python_member_function_ref` (fork name-matcher.ts:1529-1531),
/// which takes `self.`/`cls.` members of the enclosing class. A `A::b` member pointer resolves on that scope, unique
/// or same-file. A JS-family name the file binds from a package outside the
/// repository (`is_out_of_repo_binding`, through `imports`) takes no cross-file answer: lodash's `noop` is not a
/// project's stub (fork name-matcher.ts:1680-1698). The fork's other refusal there, a project import binding the name
/// to something else (`importBindsOther`, :1691), is not ported.
pub fn resolve_function_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    if name.starts_with("this.") {
        return None;
    }
    if r.language == Language::Go && name.contains('.') {
        let (receiver, member) = name.rsplit_once('.')?;
        let head = receiver.split('.').next().unwrap_or(receiver);
        if go.packages.imports(ctx, &r.file_path).iter().any(|i| i.local_name == head) {
            return go_package_function_ref(r, ctx, go);
        }
        return go_member_function_ref(receiver, member, r, ctx, go);
    }
    if r.language == Language::Python && name.contains('.') {
        return resolve_python_builtins::match_python_member_function_ref(r, ctx);
    }
    if name.contains("::") {
        return qualified_member(r, ctx);
    }
    let methods_ok = !bare_function_only(r.language);
    let classes_ok = r.language == Language::Python;
    let named: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            (n.kind == NodeKind::Function
                || (methods_ok && n.kind == NodeKind::Method)
                || (classes_ok && n.kind == NodeKind::Class))
                && same_language_family(n.language, r.language)
                && n.id != r.from_node_id
        })
        .collect();
    // A function declared inside another is in scope only in there (fork `name-matcher.ts:1601-1608`).
    let mut candidates: Vec<Node> = named
        .iter()
        .filter(|n| resolve_visibility::is_lexically_reachable(n, r, ctx))
        .cloned()
        .collect();
    if r.language == Language::Swift && candidates.iter().any(|n| n.kind == NodeKind::Method) {
        candidates = swift_implicit_self_methods(candidates, r, ctx);
        if candidates.is_empty() {
            return None;
        }
    }
    let same_file: Vec<Node> = candidates
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    // Several same-file Swift methods named alike are an overload family: a bare name hitting it is almost always a
    // same-named parameter, not a method value (fork `name-matcher.ts:1657-1667`).
    if r.language == Language::Swift
        && same_file.len() > 1
        && same_file.iter().all(|n| n.kind == NodeKind::Method)
    {
        return None;
    }
    if let Some(target) = by_position(&same_file) {
        let confidence = if same_file.len() == 1 { 0.95 } else { 0.9 };
        return Some(ResolvedRef::new(
            r,
            &target.id,
            confidence,
            ResolvedBy::FunctionRef,
        ));
    }
    // An unreachable namesake still counts against a lone cross-file guess: a name several functions use for
    // themselves is as likely a local's (fork `name-matcher.ts:1688`).
    match (candidates.as_slice(), named.len()) {
        ([only], 1) if !(is_js_family(r.language) && is_out_of_repo_binding(name, r, ctx, imports)) => {
            Some(ResolvedRef::new(r, &only.id, 0.8, ResolvedBy::FunctionRef))
        }
        _ => None,
    }
}
