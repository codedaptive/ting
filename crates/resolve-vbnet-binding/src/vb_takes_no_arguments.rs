//! `vb_takes_no_arguments`: whether VB.NET can call a method with no arguments.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;

use crate::vb_code_window::vb_code_window;
use resolve_vbnet_types::{split_vb_args, vb_close_paren};

/// `(Of`: type parameters come before the parameters.
static OF_LIST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^\s*\(\s*Of\b").ok());
/// A `(` after optional whitespace: the parameter list opens.
static OPEN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*\(").ok());
/// An attribute block, dropped from a parameter.
static ATTRIBUTE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"<[^<>]*>").ok());
/// A parameter a call may leave out.
static OPTIONAL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:(?:ByVal|ByRef)\s+)*(?:Optional|ParamArray)\b").ok());

/// Whether VB.NET can call a method with no arguments (fork `takesNoArguments`, vbnet-receivers.ts:1596-1624): read
/// from its first seven code lines joined, its `Sub` or `Function` head (the name bracketed or not) declares no
/// parameter list, or one whose every parameter, attributes and leading whitespace or `_` dropped, is empty or
/// `Optional` or a `ParamArray`. True when no head names it, or when its `(Of …)` list or parameter list does not
/// close.
pub fn vb_takes_no_arguments(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    let start = n.start_line.saturating_sub(1) as usize;
    let code = vb_code_window(&n.file_path, start, start + 7, ctx);
    let Some(mut at) = head_end(&code, unescaped(&n.name)) else {
        return true;
    };
    if OF_LIST.as_ref().is_some_and(|re| re.is_match(&code[at..])) {
        // The fork's `closeParen(…) + 1` is 0 for an unclosed list, and it reads no parameters from 0.
        let Some(close) = code[at..].find('(').and_then(|open| vb_close_paren(&code, at + open)) else {
            return true;
        };
        at = close + 1;
    }
    let params = OPEN.as_ref().and_then(|re| re.find(&code[at..])).and_then(|open| split_vb_args(&code, at + open.end() - 1));
    let (Some(params), Some(attribute), Some(optional)) = (params, ATTRIBUTE.as_ref(), OPTIONAL.as_ref()) else {
        return true;
    };
    params.iter().all(|p| {
        let stripped = attribute.replace_all(p, "");
        let param = stripped.trim_start_matches(|ch: char| ch.is_whitespace() || ch == '_');
        param.is_empty() || optional.is_match(param)
    })
}

/// `Name` for an escaped `[Name]` (fork `unescaped`, vbnet-receivers.ts:1481-1484).
fn unescaped(name: &str) -> &str {
    name.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or(name)
}

/// The byte after the first `Sub name` or `Function name` head (`[name]` too) not followed by more of a name or a
/// type character: the fork's `\b(?:Sub|Function)\s+\[?name\]?(?![\w$%&!#@])`, whose `]` is given back when more of a
/// name follows it.
fn head_end(code: &str, name: &str) -> Option<usize> {
    let re = Regex::new(&format!(r"(?i)\b(?:Sub|Function)\s+\[?{}(\])?", regex::escape(name))).ok()?;
    let goes_on = |at: usize| code[at..].starts_with(|ch: char| ch.is_ascii_alphanumeric() || "_$%&!#@".contains(ch));
    let mut from = 0;
    while let Some(c) = re.captures_at(code, from) {
        let m = c.get(0)?;
        if !goes_on(m.end()) {
            return Some(m.end());
        }
        if c.get(1).is_some() {
            return Some(m.end() - 1);
        }
        from = m.start() + code[m.start()..].chars().next().map_or(1, char::len_utf8);
    }
    None
}
