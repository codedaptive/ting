//! `text_report`: the orphans report as text for a reader.

use super::{js_number_value, TEXT_EVIDENCE_CAP};
use tool_orphans_report::{GuessEdge, GuessedEntry, OrphanEntry, OrphansOutput};
use tool_support_completeness::completeness_line;
use tool_support_state::{index_state_line, stale_file_lines};

/// The fork's `textReport` (render.ts): the header with the merge base's first seven characters, the list of
/// symbols with no callers found (followed by the unread-file note when the text search could not read some files),
/// the list of those with no callers found unless the guess is right, each with its evidence, the excluded summary,
/// the added count, the pre-image note when some pre-images were unread, the line saying which kinds were checked,
/// the completeness line (`completeness_line`), on the lines after it one `Stale:` line per listed file that differs
/// on disk (`stale_file_lines`; none when `stale_files` is empty), then the `Index:` line of each index layer it was
/// read from (`index_state_line`; none when `index_state` is empty). Ends with a newline.
pub fn text_report(out: &OrphansOutput<tool_support_completeness::Completeness>) -> String {
    let r = &out.report;
    let merge_base: String = out.merge_base.chars().take(7).collect();
    let mut lines = vec![format!("orphans — {} (merge base {merge_base})", out.basis), String::new()];
    lines.push(format!("symbols with no callers found ({})", r.orphans.len()));
    lines.extend(r.orphans.iter().map(entry_line));
    if r.search_unread > 0 {
        lines.push(format!(
            "text search could not read {} indexed file(s); a mention there would be missed",
            r.search_unread
        ));
    }
    lines.push(String::new());
    lines.push(format!("symbols with no callers found unless the guess is right ({})", r.guessed.len()));
    for g in &r.guessed {
        lines.push(entry_line(&g.entry));
        guess_lines(g, &mut lines);
    }
    lines.push(String::new());
    let x = &r.excluded;
    lines.push(format!(
        "excluded: test {}, implementation {}, constructor {}, entry {}",
        x.test, x.implementation, x.constructor, x.entry
    ));
    lines.push(format!("added symbols: {}", r.added));
    if r.pre_image_unread > 0 {
        lines.push(format!(
            "pre-image unread: {} file(s); their symbols were taken as added by changed line alone (every symbol, in a file git reported no changed lines for)",
            r.pre_image_unread
        ));
    }
    lines.push(
        "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)"
            .into(),
    );
    lines.push(completeness_line(&out.completeness));
    if !out.stale_files.is_empty() {
        lines.push(stale_file_lines(&out.stale_files));
    }
    if !out.index_state.is_empty() {
        lines.push(index_state_line(&out.index_state));
    }
    format!("{}\n", lines.join("\n"))
}

/// One entry: `  <path>:<start>-<end>  <kind>  <name>`, the span's `L` marks dropped when it is `L<n>-L<n>` (any
/// other span as it is), then the external conformances when there are any.
fn entry_line(e: &OrphanEntry) -> String {
    let span = line_span(&e.span).unwrap_or_else(|| e.span.clone());
    let note = match &e.external_conformances {
        Some(names) if !names.is_empty() => format!("  (type conforms to {})", names.join(", ")),
        _ => String::new(),
    };
    format!("  {}:{span}  {}  {}{note}", e.path, e.kind, e.name)
}

/// `<start>-<end>` for a span of the form `L<digits>-L<digits>`, else `None`.
fn line_span(span: &str) -> Option<String> {
    let (start, end) = span.strip_prefix('L')?.split_once("-L")?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(start) && digits(end)).then(|| format!("{start}-{end}"))
}

/// A guessed entry's evidence, each line led by its kind: edges, unresolved references, then mentions.
fn guess_lines(g: &GuessedEntry, lines: &mut Vec<String>) {
    capped("edge", &g.edges, g.edge_count, edge_text, lines);
    capped("unresolved", &g.unresolved, g.unresolved_count, |u| format!("← {} {}  {}:{}", u.kind, u.name, u.path, u.line), lines);
    capped("mention", &g.mentions, g.mention_count, |m| format!("{}:{}", m.path, m.line), lines);
}

/// At most `TEXT_EVIDENCE_CAP` lines of one evidence kind, then `+N more` when `total` counts more.
fn capped<T>(kind: &str, items: &[T], total: usize, text: impl Fn(&T) -> String, lines: &mut Vec<String>) {
    let shown = &items[..items.len().min(TEXT_EVIDENCE_CAP)];
    lines.extend(shown.iter().map(|x| format!("      {kind:<11}{}", text(x))));
    let more = total.saturating_sub(shown.len());
    if more > 0 {
        lines.push(format!("      {kind:<11}+{more} more"));
    }
}

/// `← <kind> from <source>  <path>:<line>  (<resolvedBy>, confidence <c>)`: `no resolvedBy` when the resolver
/// recorded none, the confidence only when recorded, and an empty part left out, as the fork's filter does.
fn edge_text(g: &GuessEdge) -> String {
    let resolved_by = g.resolved_by.clone().unwrap_or_else(|| "no resolvedBy".into());
    let confidence = g.confidence.map(|c| format!("confidence {}", js_number_value(c)));
    let how: Vec<String> = [Some(resolved_by), confidence].into_iter().flatten().filter(|x| !x.is_empty()).collect();
    format!("← {} from {}  {}:{}  ({})", g.kind, g.source_name, g.source_path, g.line, how.join(", "))
}
