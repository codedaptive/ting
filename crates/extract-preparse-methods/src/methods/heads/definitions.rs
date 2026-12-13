use ::extract_base::cppmacro::methods::heads::strip_cpp_template_args;
use ::source_model::js::js_regex;
use ::source_model::js::js_replace_all;
use ::source_model::js::js_trim_units;
use ::source_model::js::js_view;
use regex::bytes::Regex;
use std::sync::LazyLock;
use super::body_open_after;
use super::qualified_callable_at;
use super::super::lex::{ident_end, literal_close, matching};

/// A method definition at the top level of a macro's expansion.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CppDefinitionHead {
    /// The receiver as written, template arguments dropped (`Descriptor`, `internal::ExtensionSet`).
    pub(crate) receiver: String,
    /// The method's name (an explicit specialization's arguments dropped; an operator's kept whole).
    pub(crate) name: String,
    /// The text before the receiver, trimmed: specifiers and the return type (`inline const FileDescriptor*`).
    pub(crate) return_text: Vec<u16>,
    /// Everything up to the body's `{`, whitespace collapsed to one space and trimmed.
    pub(crate) head: String,
}

/// The method definitions at the top level of a macro's expansion `units`, in order: a qualified name with an
/// argument list and a body, the text since the last top-level `;`, `}` or body its leading text. A body or a group
/// that is no definition (a namespace's, a class's, a statement's) is stepped over whole; an unbalanced one ends
/// the reading.
pub(crate) fn cpp_definition_heads(units: &[u16]) -> Vec<CppDefinitionHead> {
    static SPACES: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\s+", ""));
    let view = js_view(units);
    let mut heads = Vec::new();
    // Where the current top-level declaration began.
    let mut segment = 0;
    let mut i = 0;
    while i < view.len() {
        let c = view[i];
        if c == b'"' || c == b'\'' {
            i = literal_close(&view, i);
            continue;
        }
        if c == b';' || c == b'}' {
            i += 1;
            segment = i;
            continue;
        }
        if c == b'{' || c == b'(' {
            let Some(close) = matching(&view, i, c, if c == b'{' { b'}' } else { b')' }) else { return heads };
            if c == b'{' {
                segment = close + 1;
            }
            i = close + 1;
            continue;
        }
        let starts = c.is_ascii_alphabetic() || c == b'_' || (c == b':' && view.get(i + 1) == Some(&b':'));
        let Some((segments, open)) = starts.then(|| qualified_callable_at(units, &view, i)).flatten() else {
            i = ident_end(&view, i).unwrap_or(i + 1);
            continue;
        };
        let Some(close) = matching(&view, open, b'(', b')') else { return heads };
        let Some(body) = body_open_after(&view, close + 1) else {
            i = close + 1;
            continue;
        };
        // An explicit specialization's arguments (`Read<int32_t, TYPE_INT32>`) are no part of its name.
        let (last, qualifier) = segments.split_last().map_or((String::new(), &[][..]), |(l, q)| (l.clone(), q));
        let name = if last.starts_with("operator") { last } else { strip_cpp_template_args(&last) };
        let receiver = strip_cpp_template_args(&qualifier.join("::"));
        if !receiver.is_empty() {
            let collapsed = match &*SPACES {
                Some(re) => js_replace_all(&units[segment..body], re, |_| vec![u16::from(b' ')]),
                None => units[segment..body].to_vec(),
            };
            heads.push(CppDefinitionHead {
                receiver,
                name,
                return_text: js_trim_units(&units[segment..i]).to_vec(),
                head: String::from_utf16_lossy(js_trim_units(&collapsed)),
            });
        }
        let Some(body_close) = matching(&view, body, b'{', b'}') else { return heads };
        i = body_close + 1;
        segment = i;
    }
    heads
}
