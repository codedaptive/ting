//! `element_bindings`: the bindings loop over an opening tag in the fork's `scanMarkup`
//! (`src/extraction/vue-template-calls.ts`).

use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use super::{directive_kind, identifiers, Directive, TagAttr};

/// Vue's own `v-for` split: aliases, then `in` or `of`, then the source expression.
static FOR_ALIAS: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"([\s\S]*?)\s+(?:in|of)\s+(\S[\s\S]*)", ""));

/// What an element's attributes (`attrs`, over the masked file's `js_view` `s`) bind for itself and its subtree:
/// the names a `v-for`'s aliases and a slot-props pattern hold (None when it binds none), whether it carries
/// `v-pre`, and the range of its `v-for`'s source expression (the last `v-for` that splits).
pub(crate) fn element_bindings(s: &[u8], attrs: &[TagAttr]) -> (Option<HashSet<String>>, bool, Option<Range<usize>>) {
    let mut own: Option<HashSet<String>> = None;
    let mut pre = false;
    let mut for_source = None;
    for attr in attrs {
        if attr.name == "v-pre" {
            pre = true;
        }
        let Some(value) = attr.value.clone() else { continue };
        let text = &s[value.clone()];
        match directive_kind(&attr.name) {
            Some(Directive::For) => {
                let split = FOR_ALIAS.as_ref().and_then(|re| re.captures(text));
                if let Some((aliases, source)) = split.as_ref().and_then(|c| Some((c.get(1)?, c.get(2)?))) {
                    own.get_or_insert_with(HashSet::new).extend(identifiers(aliases.as_bytes()));
                    for_source = Some(value.start + source.start()..value.end);
                }
            }
            Some(Directive::Slot) => own.get_or_insert_with(HashSet::new).extend(identifiers(text)),
            _ => {}
        }
    }
    (own, pre, for_source)
}
