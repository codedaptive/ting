//! `read_swift_call`: read how a bare Swift call is written at its site.

use std::sync::OnceLock;

use regex::Regex;

use crate::receiver_name::receiver_name;
use crate::swift_call::SwiftCall;
use crate::swift_call_kind::SwiftCallKind;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// Where the call to `name` starts in `line`: at the reference's column when the name is written there, else at the
/// first `name` (no word character before it) followed by `(`, `{`, `<` or `[`.
fn call_start(line: &str, name: &str, column: usize) -> Option<usize> {
    let at_column = line
        .get(column..)
        .is_some_and(|rest| rest.starts_with(name))
        && !line[..column].chars().next_back().is_some_and(is_word);
    if at_column {
        return Some(column);
    }
    line.match_indices(name).map(|(at, _)| at).find(|&at| {
        let free = !line[..at].chars().next_back().is_some_and(is_word);
        let opens = line[at + name.len()..]
            .trim_start()
            .starts_with(['(', '{', '<', '[']);
        free && opens
    })
}

/// How a bare Swift call is written at its site (fork `swiftCallShape`), read from the reference's line: no `.` before
/// it is bare; `self.` / `Self.` / `super.` (not `self[i].` or `self.items.`, which are chains) is through self or
/// super; anything else is chained, with its receiver (`receiver_name`), its first argument label and the type a
/// construction just before it makes (`JSONDecoder().decode(…)`). `None` when the line cannot be read or does not
/// hold the name.
pub fn read_swift_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<SwiftCall> {
    static PLAIN: OnceLock<Regex> = OnceLock::new();
    static OPTIONAL_DOT: OnceLock<Regex> = OnceLock::new();
    static LABEL: OnceLock<Regex> = OnceLock::new();
    static CONSTRUCTED: OnceLock<Regex> = OnceLock::new();
    let plain = PLAIN.get_or_init(|| {
        Regex::new(r"(?:^|[^\w$.)\]])(self|Self|super)\s*[?!]?\s*\.\s*$")
            .expect("the self pattern is a valid regex")
    });
    let optional_dot = OPTIONAL_DOT.get_or_init(|| {
        Regex::new(r"[?!]\s*\.").expect("the optional-chain pattern is a valid regex")
    });
    let label = LABEL.get_or_init(|| {
        Regex::new(r"^\s*\(\s*([A-Za-z_]\w*)\s*:(:)?").expect("the label pattern is a valid regex")
    });
    let constructed = CONSTRUCTED.get_or_init(|| {
        Regex::new(r"(?:^|[^\w$.])([A-Z][\w$]*)\s*(?:<[^<>()]*>)?\s*\([^()]*\)\s*[?!]?\s*\.\s*$")
            .expect("the construction pattern is a valid regex")
    });
    let text = ctx.read_file(&r.file_path)?;
    let line = text.split('\n').nth((r.line as usize).checked_sub(1)?)?;
    let line = line.strip_suffix('\r').unwrap_or(line);
    let name = &r.reference_name;
    let start = call_start(line, name, r.column as usize)?;
    let (before, after) = (&line[..start], &line[start + name.len()..]);
    let mut call = SwiftCall {
        kind: SwiftCallKind::Bare,
        receiver: String::new(),
        label: String::new(),
        subscript: after.trim_start().starts_with('['),
        constructed: None,
    };
    if !before.trim_end().ends_with('.') {
        return Some(call);
    }
    if let Some(found) = plain.captures(before) {
        call.kind = if &found[1] == "super" {
            SwiftCallKind::OnSuper
        } else {
            SwiftCallKind::OnSelf
        };
        return Some(call);
    }
    call.kind = SwiftCallKind::Chained;
    call.receiver = receiver_name(&optional_dot.replace_all(before, "."));
    call.label = match label.captures(after) {
        Some(c) if c.get(2).is_none() => c[1].to_string(),
        _ => String::new(),
    };
    call.constructed = constructed.captures(before).map(|c| c[1].to_string());
    Some(call)
}
