//! `js_binding_encloses_reference`: whether a JS/TS function binds a name in a scope that holds at a reference
//! (4fdda779 name-matcher.ts:13797-13840).

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use ::strip_comments_strings::blank_string_contents;

use crate::js_block_end::js_block_end;
use crate::js_body_end::js_body_end;
use crate::js_for_statement_open_at_end::js_for_statement_open_at_end;
use crate::js_function_code_through::js_function_code_through;
use crate::js_parameter_list_matches::js_parameter_list_matches;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_text::is_js_word_char;
use resolve_base_text::rust_byte_column;

/// JavaScript's `\s` in a `regex` pattern: White_Space without U+0085, plus U+FEFF.
const S: &str = r"[\s\x{FEFF}&&[^\x{85}]]";
/// A function longer than this, in UTF-16 units through the reference, is not read again (`:13812`).
const CUT_LIMIT: usize = 100_000;

/// Whether `func`, the function `r` sits in, binds `name` in a scope that holds at `r` (the fork's
/// `jsBindingEnclosesReference`): a `var`/`let`/`const`, `function` or `class` whose block (or `for` statement) is
/// still open there, a parameter list whose body is, or a lone arrow parameter `name =>` whose body is. A
/// `const X = require('./x')` binds the import itself. Brackets in strings, template literals and regex literals open
/// no scope. The code is the function's through `r`'s line, cut at its column (UTF-16 units, read against the
/// original line); past `CUT_LIMIT` the answer is no.
pub fn js_binding_encloses_reference(name: &str, func: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let through = file_lines(ctx, &r.file_path)
        .map(|lines| js_function_code_through(func, &lines, &r.file_path, r.line))
        .unwrap_or_default();
    let line_start = through.rfind('\n').map_or(0, |nl| nl + 1);
    let line = usize::try_from(r.line).ok().and_then(|l| file_lines(ctx, &r.file_path)?.get(l.checked_sub(1)?).cloned());
    let mut end = (line_start + rust_byte_column(line.as_deref().unwrap_or(""), r.column)).min(through.len());
    while !through.is_char_boundary(end) {
        end -= 1;
    }
    let cut = &through[..end];
    if cut.encode_utf16().count() > CUT_LIMIT {
        return false;
    }
    let mut regexes = Vec::new();
    let mut bytes = blank_string_contents(cut, Some(&mut regexes)).into_bytes();
    for pair in regexes.chunks_exact(2) {
        bytes[pair[0] + 1..pair[1]].fill(b' ');
    }
    let code = String::from_utf8_lossy(&bytes);
    let n = regex::escape(name);
    declared_in_scope(&code, &n) || parameter_in_scope(&code, name) || lone_parameter_in_scope(&code, &n)
}

/// The declaration pattern (`:13818-13826`), its look-aheads read by hand: a `const`/`let`/`var` of the name not
/// followed by `[\w$]` or by `,`, `]` or `}` (a destructuring's), skipped when its value is a `require(`/`import(`;
/// or a `function`/`class` of it. A `for` head's declaration holds through its statement, any other through its block.
fn declared_in_scope(code: &str, n: &str) -> bool {
    let Some(declaration) = cached_regex(&format!(
        r"(?-u:\b)(?:(?:const|let|var){S}+({n})({S}*={S}*(?:await{S}+)?(?:require|import){S}*\()?|(?:function|class){S}+({n}))"
    )) else {
        return false;
    };
    let mut from = 0;
    while let Some(m) = declaration.captures_at(code, from) {
        let (Some(whole), Some(named)) = (m.get(0), m.get(1).or_else(|| m.get(3))) else {
            return false;
        };
        let after = &code[named.end()..];
        let destructured = m.get(1).is_some() && after.trim_start_matches(is_js_space).starts_with([',', ']', '}']);
        if after.starts_with(is_js_word_char) || destructured {
            from = whole.start() + 1;
            continue;
        }
        from = whole.end();
        if m.get(2).is_some() {
            continue;
        }
        if declaration_open_at_end(code, whole.start()) {
            return true;
        }
    }
    false
}

/// Whether the declaration starting at byte `at` still holds at `code`'s end: through its statement when the 16
/// bytes before it end in a `for (` head, else through its block.
fn declaration_open_at_end(code: &str, at: usize) -> bool {
    let Some(for_head) = cached_regex(&format!(r"(?-u:\b)for{S}*(?:await{S}*)?\({S}*$")) else {
        return false;
    };
    let mut window = at.saturating_sub(16);
    while !code.is_char_boundary(window) {
        window += 1;
    }
    if for_head.is_match(&code[window..at]) {
        js_for_statement_open_at_end(code, at)
    } else {
        js_block_end(code, at) == code.len()
    }
}

/// Each parameter list naming `name` (`:13827-13830`) whose body, a block after `{` or an arrow's after `=>`, is open.
fn parameter_in_scope(code: &str, name: &str) -> bool {
    js_parameter_list_matches(code, name).into_iter().any(|(_, end)| {
        let open_end = if code.as_bytes()[end - 1] == b'{' { js_block_end(code, end) } else { js_body_end(code, end) };
        open_end == code.len()
    })
}

/// A lone arrow parameter `name =>` where an expression starts (`:13831-13838`), never a return type's last name
/// (`(): Bounds =>`, a `:` after `)` within the 200 bytes before it), whose body is still open.
fn lone_parameter_in_scope(code: &str, n: &str) -> bool {
    let Some(lone) = cached_regex(&format!(
        r"(^|[(,=\[{{?:]|=>|(?-u:\b)(?:return|async|default|yield|await)){S}*{n}{S}*=>"
    )) else {
        return false;
    };
    let open = lone.captures_iter(code).any(|m| {
        let (Some(whole), Some(lead)) = (m.get(0), m.get(1)) else {
            return false;
        };
        if lead.as_str() == ":" {
            let mut window = whole.start().saturating_sub(200);
            while !code.is_char_boundary(window) {
                window += 1;
            }
            if code[window..whole.start()].trim_end_matches(is_js_space).ends_with(')') {
                return false;
            }
        }
        js_body_end(code, whole.end()) == code.len()
    });
    open
}
