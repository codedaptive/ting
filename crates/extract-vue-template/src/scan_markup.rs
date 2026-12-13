//! `scan_markup`: the fork's `scanMarkup` (`src/extraction/vue-template-calls.ts`).

use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::index_of;
use ::source_files::js::js_regex;
use super::{
    directive_kind, element_bindings, parse_open_tag, scan_expression, Directive, MarkupFrame, VueTemplateCall,
    VOID_ELEMENTS,
};

static CLOSE_TAG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^</([A-Za-z][^\s/>]*)\s*>", ""));

/// Appends to `out` the calls in the markup `range` of the masked component file (`units`, and its `js_view`
/// `s`): each `{{ }}` interpolation in text (to its first `}}`), and the values of the expression, handler and
/// `v-for`-source directives of each opening tag, scanned with the names in scope: the `v-for` aliases and slot
/// props of every open element, an element's own included for its attributes. A closing tag closes the nearest
/// open element of its name (any case); a `v-pre` element's tag and subtree are not scanned; void elements and
/// self-closed tags open nothing.
pub(crate) fn scan_markup(units: &[u16], s: &[u8], range: Range<usize>, out: &mut Vec<VueTemplateCall>) {
    let Some(close_tag) = CLOSE_TAG.as_ref() else { return };
    let end = range.end;
    let mut stack: Vec<MarkupFrame> = Vec::new();
    // The next `{{` at or after `i`, searched for again only once `i` passes it.
    let mut next_mustache: Option<usize> = None;
    let mut i = range.start;
    while i < end {
        let mustache = match next_mustache {
            Some(at) if at >= i => at,
            _ => index_of(s, b"{{", i).filter(|&at| at < end).unwrap_or(end),
        };
        next_mustache = Some(mustache);
        let next_tag = index_of(s, b"<", i).filter(|&at| at < end).unwrap_or(end);
        if mustache < next_tag {
            let expr_end = index_of(s, b"}}", mustache + 2).filter(|&at| at <= end).unwrap_or(end);
            if !stack.iter().any(|f| f.pre) {
                let local = |name: &str| stack.iter().any(|f| f.locals.as_ref().is_some_and(|l| l.contains(name)));
                scan_expression(s, mustache + 2, expr_end, &local, out);
            }
            i = expr_end + 2;
            continue;
        }
        if next_tag >= end {
            break;
        }
        if let Some(caps) = close_tag.captures(&s[next_tag..]) {
            let name = caps.get(1).map_or_else(String::new, |m| {
                String::from_utf16_lossy(&units[next_tag + m.start()..next_tag + m.end()])
            });
            if let Some(k) = stack.iter().rposition(|f| f.tag == name || f.tag.to_lowercase() == name.to_lowercase()) {
                stack.truncate(k);
            }
            i = next_tag + caps.get(0).map_or(1, |m| m.end());
            continue;
        }
        if !s.get(next_tag + 1).is_some_and(u8::is_ascii_alphabetic) {
            i = next_tag + 1;
            continue;
        }
        let tag = parse_open_tag(units, s, next_tag, end);
        i = tag.close;
        let (own, pre, for_source) = element_bindings(s, &tag.attrs);
        if !pre && !stack.iter().any(|f| f.pre) {
            let local = |name: &str| {
                own.as_ref().is_some_and(|o| o.contains(name))
                    || stack.iter().any(|f| f.locals.as_ref().is_some_and(|l| l.contains(name)))
            };
            for attr in &tag.attrs {
                let Some(value) = attr.value.clone() else { continue };
                match directive_kind(&attr.name) {
                    Some(Directive::Expr | Directive::On) => scan_expression(s, value.start, value.end, &local, out),
                    Some(Directive::For) => {
                        if let Some(source) = for_source.clone() {
                            scan_expression(s, source.start, source.end, &local, out);
                        }
                    }
                    _ => {}
                }
            }
        }
        if !tag.self_closing && !VOID_ELEMENTS.contains(&tag.name.to_lowercase().as_str()) {
            stack.push(MarkupFrame { tag: tag.name, locals: own, pre });
        }
    }
}
