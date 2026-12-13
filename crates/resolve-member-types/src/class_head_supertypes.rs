//! `class_head_supertypes`: the supertypes a class declaration's head names.

use std::sync::OnceLock;

use regex::Regex;

use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

fn comments() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//[^\n]*|/\*.*?\*/").expect("valid regex"))
}

fn extends_clause() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?s)(?-u:\b)(?:extends|implements)(?-u:\b)(.*)$").expect("valid regex")
    })
}

fn colon_clause() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?s)(?-u:\b)(?:class|interface|struct|record|object)\s+[A-Za-z0-9_]+[^:]*:(.*)$",
        )
        .expect("valid regex")
    })
}

fn where_clause() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?-u:\b)where(?-u:\b)").expect("valid regex"))
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The capitalized names of a clause each followed (after spaces) by `,`, its end, or the word `implements` (fork
/// `/([A-Z]\w*)\s*(?=,|$|\bimplements\b)/g`, scanned as that regex scans, a match resuming where its spaces end).
fn listed_names(clause: &str) -> Vec<String> {
    let b = clause.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_uppercase() {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && is_word(b[j]) {
            j += 1;
        }
        let mut k = j;
        while k < b.len() && b[k].is_ascii_whitespace() {
            k += 1;
        }
        let rest = &clause[k..];
        let implements = k > j
            && rest.starts_with("implements")
            && !rest.as_bytes().get(10).is_some_and(|&c| is_word(c));
        if k == b.len() || b[k] == b',' || implements {
            out.push(clause[i..j].to_string());
            i = k;
        } else {
            i += 1;
        }
    }
    out
}

/// The simple names a class declaration's head extends or implements (fork `classHeadSupertypes`): its first nine
/// lines joined, comments dropped, read up to the body's `{` with type-argument and parameter lists left out; then the
/// clause after `extends`/`implements`, or else after the `:` of `class|interface|struct|record|object Name …:`, up to a
/// `where`. Java, C# and Kotlin heads say it this way, and so does a Swift `class Leaf: Base, Marker`.
pub fn class_head_supertypes(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
    let from = (cls.start_line.max(1) as usize - 1).min(lines.len());
    let to = (cls.start_line as usize + 8).min(lines.len());
    let joined = lines[from..to].join(" ");
    let text = comments().replace_all(&joined, " ");
    let mut depth = 0u32;
    let mut head = String::new();
    for ch in text.chars() {
        match ch {
            '{' if depth == 0 => break,
            '<' | '(' => depth += 1,
            '>' | ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => head.push(ch),
            _ => {}
        }
    }
    let clause = extends_clause()
        .captures(&head)
        .or_else(|| colon_clause().captures(&head))
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    let clause = match where_clause().find(&clause) {
        Some(at) => &clause[..at.start()],
        None => &clause[..],
    };
    listed_names(clause)
}
