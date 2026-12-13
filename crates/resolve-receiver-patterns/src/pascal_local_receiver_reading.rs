//! `pascal_local_receiver_reading`: a Pascal receiver's type, read from its declaration in the routine around the
//! call, with the line that supplied it and the type as written there.

use crate::enclosing_scope_start_line::enclosing_scope_start_line;
use crate::normalize_inferred_type_name::normalize_inferred_type_name;
use crate::pascal_pointee::pascal_pointee;
use crate::pascal_receiver_matcher::pascal_receiver_matcher;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, NodeKind};

/// Skip lines over 10,000 UTF-16 units, as the fork does (`line.length`, name-matcher.ts:23621), to bound regex work
/// on generated statements.
const MAX_LINE: usize = 10_000;

/// A routine header (fork `pascalRoutineHeaderIndex`, name-matcher.ts:23382): its keywords fold ASCII case only, as a
/// JavaScript `/i` pattern without `u` does. Not `driver::pascal`'s header reading, whose pattern is another file's
/// (pascal-scope.ts).
const HEADER: &str =
    r"^(?:(?i-u:class)\s+)?(?i-u:procedure|function|constructor|destructor|operator)\s+[A-Za-z_]";

/// The fork's Pascal path of `inferLocalReceiverType` (name-matcher.ts:23596-23631, :23706-23709). The answer is the
/// normalized type, the 1-based line that declares it and the capture as that line writes it; a pointer or
/// class-reference type is read through to the type it stands for (`pascal_pointee`, :23629).
/// The calling routine's own lines run from its header (the nearest at or above the call, not above the enclosing
/// scope's start) to the call, and there a name list declares the receiver too (`LA, LB: TKeySet`). They are scanned
/// nearest first; when they declare nothing, the lines from the scope start to the header are scanned nearest first
/// without name lists. A routine nested in another (a Pascal function whose qualified name holds `::`) that does not
/// span the scope start keeps its lines to itself: none of them is read (fork `pascalNestedRoutineLines`,
/// :23434-23451). The fork memoizes its scans per context; their answers are the plain scans' here.
pub fn pascal_local_receiver_reading(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<(String, usize, String)> {
    let plain = pascal_receiver_matcher(receiver, false)?;
    let listed = pascal_receiver_matcher(receiver, true)?;
    let header = cached_regex(HEADER)?;
    let lines = file_lines(ctx, &r.file_path)?;
    let call = usize::try_from(r.line.max(1))
        .ok()?
        .saturating_sub(1)
        .min(lines.len().checked_sub(1)?);
    let start = usize::try_from(enclosing_scope_start_line(r, ctx).max(1))
        .ok()?
        .saturating_sub(1);
    // The nearest header at or above the call, held to the scope start: the fork's max(startIdx, header index).
    let own_from = (start..=call)
        .rev()
        .find(|&i| header.is_match(&lines[i]))
        .unwrap_or(start);
    let nested = nested_routine_spans(r, start, ctx);
    let declared = |i: usize| {
        let line = &lines[i];
        let in_nested = nested.iter().any(|&(lo, hi)| (lo..=hi).contains(&(i + 1)));
        if line.is_empty() || in_nested || line.encode_utf16().take(MAX_LINE + 1).count() > MAX_LINE {
            return None;
        }
        let captures = if i >= own_from { listed(line) } else { plain(line) };
        captures.into_iter().find_map(|raw| {
            let name = normalize_inferred_type_name(&raw)?;
            Some((pascal_pointee(&name, ctx).unwrap_or(name), i + 1, raw))
        })
    };
    (own_from..=call)
        .rev()
        .find_map(declared)
        .or_else(|| (start..own_from).rev().find_map(declared))
}

/// The 1-based line spans of the file's nested Pascal routines that do not hold the 0-based line `start` (fork
/// `pascalNestedRoutineLines`): a function qualified under the routine it is in. The fork's spans are 0-based; 1-based
/// ones keep a start line of 0 (the fork's -1) unsigned. An end line before the start line (0, none recorded) is read
/// as the start line, the fork's `endLine ?? startLine`.
fn nested_routine_spans(r: &UnresolvedRef, start: usize, ctx: &dyn ResolutionContext) -> Vec<(usize, usize)> {
    ctx.shared_nodes_in_file(&r.file_path)
        .iter()
        .filter(|n| n.kind == NodeKind::Function && n.language == Language::Pascal && n.qualified_name.contains("::"))
        .filter_map(|n| {
            let lo = usize::try_from(n.start_line).ok()?;
            Some((lo, usize::try_from(n.end_line).ok()?.max(lo)))
        })
        .filter(|&(lo, hi)| lo > start + 1 || hi < start + 1)
        .collect()
}
