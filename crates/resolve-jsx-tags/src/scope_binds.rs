//! `scope_binds`: whether a function's code binds a name by a line (4fdda779 callback-synthesizer.ts:2325-2333).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

use resolve_jsx_scopes::SpanTags;
use resolve_js_code_binds_name::js_code_binds_name;

/// Whether `func`'s code (`names`, its span) binds `name` by `line`: a `const`, a parameter (`js_code_binds_name`)
/// or a destructured name (`destructured_by`). Only a name it also writes outside a tag can be bound there.
pub(crate) fn scope_binds(
    names: &SpanTags,
    func: &Node,
    name: &str,
    line: u32,
    file: &str,
    ctx: &dyn ResolutionContext,
) -> bool {
    let index = usize::try_from(line.saturating_sub(func.start_line)).unwrap_or(usize::MAX);
    names.bare.contains(name)
        && (js_code_binds_name(name, func, file, line, ctx) || names.destructured_by(name, index))
}
