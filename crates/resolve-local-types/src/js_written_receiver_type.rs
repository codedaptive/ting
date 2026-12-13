//! `js_written_receiver_type`: a JS-family local's type as its declaration writes it.

use crate::infer_local_receiver_evidence::infer_local_receiver_evidence;
use resolve_receiver_patterns::js_receiver_matcher;
use resolve_receiver_patterns::normalize_inferred_type_name;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The fork's `decl.raw` for a TypeScript or JavaScript local (name-matcher.ts:24800-24807): when the declaration
/// `infer_local_receiver_evidence` reads types `receiver` as `type_name`, the first capture on that line whose
/// normalized name is `type_name`, unnormalized (`new pino.Logger()` gives `pino.Logger`, `x: Logger` gives
/// `Logger`). The import pin reads the written name, so a namespace import's member keeps its namespace. `None` when
/// no declaration is read or it types the receiver otherwise.
pub fn js_written_receiver_type(
    receiver: &str,
    type_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let (name, line) = infer_local_receiver_evidence(receiver, r, ctx)?;
    if name != type_name {
        return None;
    }
    let text = file_lines(ctx, &r.file_path)?.get(line.checked_sub(1)?)?.clone();
    js_receiver_matcher(receiver)?(&text)
        .into_iter()
        .find(|raw| normalize_inferred_type_name(raw).as_deref() == Some(type_name))
}
