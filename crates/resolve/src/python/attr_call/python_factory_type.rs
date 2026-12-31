use std::collections::BTreeSet;
use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::text::python_line_at;
use ::shared::Node;

use super::{
    python_annotated_return, python_class_named, python_factory_returns, python_find_method, python_lines,
    python_return_annotation, PythonDefKind, PythonTypeAnswer,
};

const MAX_DEPTH: usize = 3;

static ASYNC_DEF: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^async\s+def(?-u:\b)").ok());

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
    match f.signature.as_deref().and_then(python_return_annotation) {
        Some(annotation) => python_annotated_return(annotation, receiver, &f.file_path, ctx),
        None => python_factory_returns(&f, &lines, receiver.as_ref(), ctx, read, depth),
    }
}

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
