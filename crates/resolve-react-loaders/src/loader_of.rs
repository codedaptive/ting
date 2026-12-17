//! `loader_of`: the loader function an initializer hands a lazy wrapper (4fdda779 frameworks/react.ts:759-786).

use std::sync::LazyLock;

use regex::Regex;

use crate::conditional_loader::conditional_loader;
use resolve_react_bindings::function_parts;
use resolve_react_bindings::js_regex;
use shared_text::trim_js_whitespace as js_trim;
use resolve_framework_object_literal::match_bracket;
use resolve_react_bindings::object_entries;
use resolve_react_bindings::top_level_items;

static CALL: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    js_regex(r"^[A-Za-z_$][\w$]*(?:\s*\.\s*[A-Za-z_$][\w$]*)*\s*(?:<[^()]*>)?\s*\(")
});

/// The first function among the call's arguments, through the wrappers around it (`Loadable(lazy(() =>
/// import('./x')))`) and before the options after it (`dynamic(…, { ssr: false })`), or an options object's
/// `loader` (`Loadable({ loader: () => import(…) })`); else the loader of a conditional's one loading branch. `None`
/// for an initializer that is no such call.
pub(crate) fn loader_of(text: &str) -> Option<String> {
    let s = js_trim(text);
    let Some(call) = CALL.as_ref().ok()?.find(s) else {
        return conditional_loader(s);
    };
    let open = call.end() - 1;
    let close = match_bracket(s, open)?;
    for arg in top_level_items(&s[open + 1..close]) {
        let item = js_trim(arg);
        if item.is_empty() {
            continue;
        }
        if function_parts(item).is_some() {
            return Some(item.to_string());
        }
        if item.starts_with('{') {
            if match_bracket(item, 0) == Some(item.len() - 1) {
                let entries = object_entries(&item[1..item.len() - 1]);
                if let Some(loader) = entries
                    .props
                    .get("loader")
                    .filter(|l| function_parts(l).is_some())
                {
                    return Some(loader.clone());
                }
            }
            continue;
        }
        if let Some(inner) = loader_of(item) {
            return Some(inner);
        }
    }
    conditional_loader(s)
}
