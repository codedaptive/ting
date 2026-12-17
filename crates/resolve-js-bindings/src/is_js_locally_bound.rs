//! `is_js_locally_bound`: whether a JS/TS file binds a name itself.

use std::sync::PoisonError;

use resolve_name_memo::ExactNameMemo;
use crate::js_declares::js_declares;
use crate::js_has_parameter::js_has_parameter;
use crate::js_keyword_sites::js_keyword_sites;
use crate::js_name_at::js_name_at;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::is_js_word_char;

/// Whether the file at `file`, read through `memo`, binds `name` itself (fork `isLocallyBoundJsName`,
/// `name-matcher.ts:14085-14100`): a `const`/`let`/`var` declaration of it that binds no import (`js_declares`); a
/// `function` or `class` of that name; a parameter of a function or arrow (`js_has_parameter`); or a bare `name =>`.
/// Such a binding shadows every same-named symbol in other files. The fork's per-site search (`bindsAtSites`,
/// `14138-14171`) is used for every name: it gives the same answer as its whole-file search (`bindsAnywhere`). The
/// answer is kept per file and name in `memo` (the fork's `LOCAL_BINDING_MEMO`), so each pair is searched once per
/// resolver. A file that cannot be read binds nothing.
pub fn is_js_locally_bound(name: &str, file: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let key = (file.to_owned(), name.to_owned());
    if let Some(&known) = memo.local_bindings.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return known;
    }
    let bound = !name.is_empty()
        && memo.file(ctx, file).is_some_and(|source| {
            let text = source.text.as_str();
            js_declares(text, name)
                || names_function(text, name)
                || js_has_parameter(text, name)
                || heads_arrow(text, name)
        });
    memo.local_bindings.lock().unwrap_or_else(PoisonError::into_inner).insert(key, bound);
    bound
}

/// The fork's `fn` pattern at each `function`/`class` site (`14049`, `14149-14152`).
fn names_function(text: &str, name: &str) -> bool {
    js_keyword_sites(text, &["function", "class"]).any(|(_, start)| js_name_at(text.as_bytes(), start, name))
}

/// `name =>`: at each `=>`, the name ends where the whitespace before it starts, with no `[\w$.]` before it (fork
/// `14162-14170`).
fn heads_arrow(text: &str, name: &str) -> bool {
    text.match_indices("=>").any(|(arrow, _)| {
        let head = text[..arrow].trim_end_matches(is_js_space);
        head.strip_suffix(name).is_some_and(|before| !before.ends_with(|c: char| is_js_word_char(c) || c == '.'))
    })
}
