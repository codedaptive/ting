//! The type a Python factory call produces.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::text::python_line_at;
use shared_model::Node;

use crate::python_annotation_evidence::python_annotation_evidence;
use resolve_python_classes::{PythonDefKind, python_class_named, python_find_method, python_lines};
use crate::python_factory_returns::python_factory_returns;
use crate::python_evidence::PythonEvidence;
use resolve_python_methods::PythonTypeAnswer;

/// The factory depth past which nothing is read: a factory returning a factory's result is followed three deep.
const MAX_DEPTH: usize = 3;

// The fork's patterns (name-matcher.ts:28636, :28639, :28644), JavaScript's ASCII `\b` as `(?-u:\b)`.
static ASYNC_DEF: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^async\s+def(?-u:\b)").ok());
static RETURNS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"->\s*(.+)$").ok());
static SELF_TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:typing(?:_extensions)?\.)?Self$").ok());

/// The type the factory `callee` produces when called from `from_file` (fork `pythonFactoryType` and
/// `pythonFactoryTypeUncached`, name-matcher.ts:28587-28607 and :28609-28682, without the memo). Past depth 3,
/// `Unknown`. `Recv.f` with a capitalised `Recv` is method `f` on that class (`python_find_method`); else the callee
/// is a module-level function (`python_class_named`). Unknown when not found, its file unreadable, or `async` while
/// not `awaited` (or the reverse). A `-> T` annotation decides: `Runtime`, `Self` (the receiver class), or the class
/// `T` names. Else what its `return`s agree on (`python_factory_returns`). The callee's file goes into `read`.
pub(crate) fn python_factory_type(
    callee: &str,
    awaited: bool,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
    depth: usize,
) -> PythonTypeAnswer {
    if depth > MAX_DEPTH {
        return PythonTypeAnswer::Unknown;
    }
    let (found, receiver) = factory_callee(callee, from_file, ctx, read);
    let Some(f) = found else {
        return PythonTypeAnswer::Unknown;
    };
    read.insert(f.file_path.clone());
    let Some(lines) = python_lines(ctx, &f.file_path) else {
        return PythonTypeAnswer::Unknown;
    };
    let is_async = ASYNC_DEF.as_ref().is_some_and(|re| re.is_match(python_line_at(&lines, f.start_line as usize).trim()));
    if is_async != awaited {
        return PythonTypeAnswer::Unknown;
    }
    match f.signature.as_deref().and_then(|s| RETURNS.as_ref()?.captures(s)?.get(1)) {
        Some(annotation) => annotated_return(annotation.as_str(), receiver, &f.file_path, ctx),
        None => python_factory_returns(&f, &lines, receiver.as_ref(), ctx, read, depth),
    }
}

/// The function `callee` names and the class it is called on (fork name-matcher.ts:28618-28629): `Recv.f` with a
/// capitalised `Recv` is method `f` of class `Recv` (inherited too); anything else is a module-level function.
fn factory_callee(
    callee: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
) -> (Option<Node>, Option<Node>) {
    let Some((prefix, fname)) = callee.rsplit_once('.') else {
        return (python_class_named(callee, from_file, ctx, PythonDefKind::Function), None);
    };
    let owner = prefix.rsplit('.').next().unwrap_or(prefix);
    if !owner.starts_with(|c: char| c.is_ascii_uppercase()) {
        return (python_class_named(callee, from_file, ctx, PythonDefKind::Function), None);
    }
    let receiver = python_class_named(prefix, from_file, ctx, PythonDefKind::Class);
    let method = receiver.as_ref().and_then(|r| python_find_method(r, fname, ctx, read)).map(|(m, _)| m);
    (method, receiver)
}

/// What a `-> T` annotation says the factory returns (fork name-matcher.ts:28640-28645): `Runtime`, the receiver
/// for `Self`, the class `T` names from `file`, or `Unknown`.
fn annotated_return(annotation: &str, receiver: Option<Node>, file: &str, ctx: &dyn ResolutionContext) -> PythonTypeAnswer {
    let class = match python_annotation_evidence(annotation) {
        Some(PythonEvidence::Runtime) => return PythonTypeAnswer::Runtime,
        Some(PythonEvidence::Type { name, .. }) if SELF_TYPE.as_ref().is_some_and(|re| re.is_match(&name)) => receiver,
        Some(PythonEvidence::Type { name, .. }) => python_class_named(&name, file, ctx, PythonDefKind::Class),
        _ => None,
    };
    class.map_or(PythonTypeAnswer::Unknown, PythonTypeAnswer::Class)
}
