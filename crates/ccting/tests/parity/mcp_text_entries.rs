//! The symbols an MCP tool's text answer shows, as objects the correct-answer check and the core-answer verdict
//! read.
use serde_json::{json, Value};

/// One object per (symbol, line number) shown in the lines before the first line starting `--- ` (the stderr and
/// exit markers), with string fields `name`, `kind` (only when the text shows one), `filePath` and `line`. Read from
/// these shapes:
/// - a list item `- NAME (KIND) - PATH:L1[, L2...]` with optional trailing text after ` — `;
/// - a heading `**NAME** (KIND)` whose next non-blank line is `PATH:LINE` or `**Location:** PATH:LINE`, and the
///   callers/callees target heading `**NAME** (KIND) — PATH:LINE`;
/// - node members `- NAME (KIND):LINE` after a `**Location:** PATH:LINE` line, in PATH;
/// - a `**Calls →**` or `**Called by ←**` trail of `NAME (PATH:L1[, L2...])` items;
/// - file-symbols items ``- `NAME` (KIND) ... — :LINE`` under a `**PATH** — ...` header;
/// - impact's `**PATH:**` header, then lines of `NAME:LINE, NAME:LINE, ...`, in PATH;
/// - blast's text `  RELATION ← NAME (PATH:L<a>-L<b>) ...`, its markdown list ``- `PATH:L<a>-L<b>` — NAME ...`` and
///   its table cells ``| `PATH:L<a>-L<b>` NAME — ...``, at line a.
///
/// `+N more` counts are not lines and are skipped.
pub fn mcp_text_entries(text: &str) -> Vec<Value> {
    let lines: Vec<&str> = text.lines().take_while(|l| !l.starts_with("--- ")).collect();
    let mut out = Vec::new();
    let mut ctx = Context::default();
    for (i, line) in lines.iter().enumerate() {
        if ctx.update(line) {
            continue;
        }
        let next = lines[i + 1..].iter().find(|l| !l.trim().is_empty()).copied();
        let found = item(line, &ctx)
            .or_else(|| table_cells(line))
            .or_else(|| trail_items(line).map(trail))
            .or_else(|| target_heading(line))
            .or_else(|| heading(line).map(|(name, kind)| located_after(name, kind, next)))
            .or_else(|| relation(line))
            .or_else(|| ctx.impact.and_then(|path| impact_items(line, path)));
        out.extend(found.unwrap_or_default());
    }
    out
}

/// The file the lines below a header are in: file symbols, node members, impact groups.
#[derive(Default)]
struct Context<'a> {
    file: Option<&'a str>,
    location: Option<&'a str>,
    impact: Option<&'a str>,
}

impl<'a> Context<'a> {
    /// Takes a header line into the context; true when `line` is one.
    fn update(&mut self, line: &'a str) -> bool {
        if let Some(path) = file_header(line) {
            self.file = Some(path);
        } else if let Some(path) = impact_header(line) {
            self.impact = Some(path);
        } else if let Some(loc) = line.strip_prefix("**Location:** ") {
            self.location = loc.trim().rsplit_once(':').map(|(path, _)| path).filter(|p| is_word(p));
        } else {
            return false;
        }
        true
    }
}

/// `**PATH** — ...`: the file a file-symbols answer lists.
fn file_header(line: &str) -> Option<&str> {
    let (path, _) = line.strip_prefix("**")?.split_once("** — ")?;
    is_word(path).then_some(path)
}

/// `**PATH:**`: the file an impact group lists.
fn impact_header(line: &str) -> Option<&str> {
    let path = line.trim_end().strip_prefix("**")?.strip_suffix(":**")?;
    is_word(path).then_some(path)
}

/// A `- ` line: a blast markdown item, a file symbol, a list item or a node member.
fn item(line: &str, ctx: &Context) -> Option<Vec<Value>> {
    if let Some(rest) = line.strip_prefix("- `") {
        let span = rest.split_once("` — ")
            .and_then(|(loc, tail)| span_entry(loc, tail.split_once(" (").map_or(tail, |(name, _)| name)));
        return span.or_else(|| ctx.file.and_then(|path| symbol_item(rest, path))).map(|e| vec![e]);
    }
    let rest = line.strip_prefix("- ")?;
    let (head, _) = rest.split_once(" — ").unwrap_or((rest, ""));
    if let Some((name, kind, line)) = member(head) {
        return ctx.location.filter(|_| is_number(line)).map(|path| vec![entry(name, Some(kind), path, line)]);
    }
    let (head, loc) = rest.split_once(") - ")?;
    let (name, kind) = head.rsplit_once(" (")?;
    Some(located(name, Some(kind), loc.split_once(" — ").map_or(loc, |(l, _)| l)))
}

/// `NAME (KIND):LINE`.
fn member(head: &str) -> Option<(&str, &str, &str)> {
    let (named, line) = head.rsplit_once("):")?;
    let (name, kind) = named.rsplit_once(" (")?;
    Some((name, kind, line))
}

/// ``NAME` (KIND) [signature] — :LINE`, after the leading ``- ` ``.
fn symbol_item(rest: &str, path: &str) -> Option<Value> {
    let (name, after) = rest.split_once("` (")?;
    let (kind, _) = after.split_once(')')?;
    let (_, line) = after.rsplit_once(" — :")?;
    is_number(line).then(|| entry(name, Some(kind), path, line))
}

/// The cells ``| `PATH:L<a>-L<b>` NAME — ...`` of a markdown table row.
fn table_cells(line: &str) -> Option<Vec<Value>> {
    let cells = line.strip_prefix('|')?.split('|').filter_map(|cell| cell.trim().strip_prefix('`'));
    let spans = cells.filter_map(|cell| {
        let (loc, tail) = cell.split_once("` ")?;
        span_entry(loc, tail.split_once(" — ").map_or(tail, |(name, _)| name))
    });
    Some(spans.collect())
}

/// `  RELATION ← NAME (PATH:L<a>-L<b>) [depth N]`.
fn relation(line: &str) -> Option<Vec<Value>> {
    let (rel, rest) = line.trim_start().split_once(" ← ")?;
    let (name, after) = rest.split_once(" (")?;
    let (loc, _) = after.split_once(')')?;
    is_word(rel).then(|| span_entry(loc, name)).flatten().map(|e| vec![e])
}

/// (NAME, PATH, a) for `PATH:L<a>-L<b>`.
fn span_entry(loc: &str, name: &str) -> Option<Value> {
    let (path, span) = loc.rsplit_once(":L")?;
    let (start, end) = span.split_once("-L")?;
    (is_word(path) && is_word(name) && is_number(start) && is_number(end)).then(|| entry(name, None, path, start))
}

/// `NAME:LINE, NAME:LINE, ...` under an impact header, `+N more` left out; none unless every item is that shape.
fn impact_items(line: &str, path: &str) -> Option<Vec<Value>> {
    let items = line.split(", ").filter(|item| !item.starts_with('+'));
    items.map(|item| {
        let (name, n) = item.trim().rsplit_once(':')?;
        (is_word(name) && is_number(n)).then(|| entry(name, None, path, n))
    }).collect()
}

/// The items of a `**Calls →**` or `**Called by ←**` line.
fn trail_items(line: &str) -> Option<&str> {
    line.strip_prefix("**Calls →** ").or_else(|| line.strip_prefix("**Called by ←** "))
}

/// `NAME (PATH:L1[, L2...]), ...`; a trailing `+N more` has no parenthesis and ends the loop.
fn trail(mut rest: &str) -> Vec<Value> {
    let mut out = Vec::new();
    while let Some((name, after)) = rest.split_once(" (") {
        let Some((loc, tail)) = after.split_once(')') else { break };
        out.extend(located(name.trim_start_matches(", "), None, loc));
        rest = tail;
    }
    out
}

/// `**NAME** (KIND) — PATH:LINE`, a callers or callees target.
fn target_heading(line: &str) -> Option<Vec<Value>> {
    let (name, after) = line.strip_prefix("**")?.split_once("** (")?;
    let (kind, loc) = after.split_once(") — ")?;
    (!name.is_empty() && is_word(kind)).then(|| located(name, Some(kind), loc))
}

/// `**NAME** (KIND)` as the whole line.
fn heading(line: &str) -> Option<(&str, &str)> {
    let (name, kind) = line.strip_prefix("**")?.split_once("** (")?;
    let kind = kind.trim_end().strip_suffix(')')?;
    (!name.is_empty() && is_word(kind)).then_some((name, kind))
}

/// A heading's entry from its next non-blank line, `PATH:LINE` or `**Location:** PATH:LINE`.
fn located_after(name: &str, kind: &str, next: Option<&str>) -> Vec<Value> {
    let loc = next.map(|l| l.strip_prefix("**Location:** ").unwrap_or(l));
    located(name, Some(kind), loc.unwrap_or_default())
}

/// One entry per line number of `PATH:L1[, L2...]`; none when `loc` is not that shape.
fn located(name: &str, kind: Option<&str>, loc: &str) -> Vec<Value> {
    let Some((path, lines)) = loc.trim().rsplit_once(':') else { return Vec::new() };
    if !is_word(path) {
        return Vec::new();
    }
    lines.split(", ").filter(|l| is_number(l)).map(|l| entry(name, kind, path, l)).collect()
}

fn entry(name: &str, kind: Option<&str>, path: &str, line: &str) -> Value {
    let mut e = json!({"name": name, "filePath": path, "line": line});
    if let Some(kind) = kind {
        e["kind"] = json!(kind);
    }
    e
}

fn is_word(s: &str) -> bool {
    !s.is_empty() && !s.contains(char::is_whitespace)
}

fn is_number(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}
