//! `parameter_names`: the names a parameter list declares.

use std::sync::OnceLock;

use regex::bytes::Regex;

use resolve_dart_blocks::split_parameters;
use resolve_dart_lexer::trim_space;

/// The names a parameter list declares (fork `parameterNames`, `dart-local-scope.ts:247-274`): `(Ref ref, {required
/// this.create, int count = 0})`, `([String? label])`, old-style `void cb(int x)` (`cb`), untyped closure parameters
/// `(create, {name})`, and a switch arm's pattern `Foo(:final value) =>`. Each item loses its annotations and default
/// value; its name is the identifier it ends with, before an old-style function parameter's own list.
pub(crate) fn parameter_names(list: &[u8]) -> Vec<Vec<u8>> {
    static ANNOTATION: OnceLock<Regex> = OnceLock::new();
    static NAME_AT_END: OnceLock<Regex> = OnceLock::new();
    let annotation = ANNOTATION.get_or_init(|| Regex::new(r"(?-u)@[\w$.]+(?:\s*\([^()]*\))?").expect("valid regex"));
    let name_at_end = NAME_AT_END.get_or_init(|| Regex::new(r"(?-u)([A-Za-z_$][\w$]*)$").expect("valid regex"));
    let mut names = Vec::new();
    for raw in split_parameters(list) {
        let item = annotation.replace_all(raw, &b" "[..]);
        let mut item = trim_space(&item[..item.iter().position(|&c| c == b'=').unwrap_or(item.len())]);
        if item.ends_with(b")") {
            item = trim_space(&item[..own_list_start(item)]);
        }
        if let Some(name) = name_at_end.find(item) {
            names.push(name.as_bytes().to_vec());
        }
    }
    names
}

/// Where the parenthesised group `item` ends with opens: `void cb(int x)` gives the offset of its `(`, or 0 when it
/// never opens.
fn own_list_start(item: &[u8]) -> usize {
    let mut depth = 0;
    (0..item.len())
        .rev()
        .find(|&at| match item[at] {
            b')' => {
                depth += 1;
                false
            }
            b'(' => {
                depth -= 1;
                depth == 0
            }
            _ => false,
        })
        .unwrap_or(0)
}
