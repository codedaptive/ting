//! `cpp_usings_in`: the `using`s and namespace aliases a C or C++ file writes.

use std::sync::LazyLock;

use crate::cpp_using::CppUsing;
use crate::cpp_using_kind::CppUsingKind;
use crate::js_space_class::JS_SPACE_CLASS;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_model::context::ResolutionContext;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};
use regex::{Captures, Regex};

/// The fork's `USING` (cpp-supertypes.ts:475-481): a `using namespace` directive (group 1), a `using a::b;`
/// declaration (group 2) or a `namespace x = a::b;` alias (groups 3 and 4). It is spelled as JavaScript reads it:
/// `\s` takes U+FEFF and not U+0085, `\w` and `\b` are ASCII.
static USING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    const ID: &str = "[A-Za-z_][A-Za-z0-9_]*";
    const B: &str = r"(?-u:\b)";
    let path = format!("(?:::{JS_SPACE_CLASS}*)?{ID}(?:{JS_SPACE_CLASS}*::{JS_SPACE_CLASS}*{ID})*");
    Regex::new(&format!(
        "{B}using{JS_SPACE_CLASS}+namespace{JS_SPACE_CLASS}+({path}){JS_SPACE_CLASS}*;\
         |{B}using{JS_SPACE_CLASS}+({path}{JS_SPACE_CLASS}*::{JS_SPACE_CLASS}*{ID}){JS_SPACE_CLASS}*;\
         |{B}namespace{JS_SPACE_CLASS}+({ID}){JS_SPACE_CLASS}*={JS_SPACE_CLASS}*({path}){JS_SPACE_CLASS}*;"
    ))
    .ok()
});

/// `text` without JavaScript's white space (the fork's `s.replace(/\s+/g, '')`).
fn squash(text: &str) -> String {
    text.chars().filter(|&c| !is_js_space(c)).collect()
}

/// The `using` one match of `USING` on `line` writes.
fn record(m: &Captures, line: usize) -> Option<CppUsing> {
    let using = |kind, name: &str, path: String| CppUsing { line, kind, name: name.to_owned(), path };
    if let Some(path) = m.get(1) {
        return Some(using(CppUsingKind::Directive, "", squash(path.as_str())));
    }
    if let Some(path) = m.get(2).map(|p| squash(p.as_str())) {
        let name = path.rsplit("::").next().unwrap_or_default().to_owned();
        return Some(using(CppUsingKind::Declaration, &name, path));
    }
    let (name, path) = (m.get(3)?, m.get(4)?);
    Some(using(CppUsingKind::Alias, name.as_str(), squash(path.as_str())))
}

/// Each `using` declaration and directive and namespace alias `file` writes outside its comments, in file order;
/// empty for a file that cannot be read (fork `usingsIn`, cpp-supertypes.ts:484-510).
pub fn cpp_usings_in(file: &str, ctx: &dyn ResolutionContext) -> Vec<CppUsing> {
    let (Some(using), Some(source)) = (USING.as_ref(), ctx.read_file(file)) else {
        return Vec::new();
    };
    if !source.contains("using") && !source.contains("namespace") {
        return Vec::new();
    }
    let text = strip_comments_for_regex(&source, CommentLang::Cpp);
    let (mut line, mut at) = (1, 0);
    using
        .captures_iter(&text)
        .filter_map(|m| {
            let start = m.get(0)?.start();
            line += text[at..start].bytes().filter(|&b| b == b'\n').count();
            at = start;
            record(&m, line)
        })
        .collect()
}
