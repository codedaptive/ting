//! `split_lua_method_ref`: a Lua or Luau member call's receiver and method.

use resolve_receiver_words::split_method_ref;

/// Whether every byte is JavaScript's ASCII `\w`, or a `.` when `dots`.
fn is_word(s: &str, dots: bool) -> bool {
    !s.is_empty()
        && s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || (dots && b == b'.'))
}

/// The receiver and method of a Lua or Luau call's name, and whether it was dotted: what `split_method_ref` splits
/// (`fs.readFileSync`, `Class::method`); else the method-call form `receiver:method` (fork `luaColonMatch`,
/// `^([\w.]+):(\w+)$`, name-matcher.ts:24409-24415), a receiver of words and dots (`self._re.OnClientEvent:Connect`)
/// and a one-word method, answered as dotted since the fork infers its receiver's type as it does a dotted one's
/// (`inferableReceiver`, :24504). `None` for any other shape (`a:b:c`, `a:`).
pub(crate) fn split_lua_method_ref(name: &str) -> Option<(&str, &str, bool)> {
    if let Some(split) = split_method_ref(name) {
        return Some(split);
    }
    let (receiver, method) = name.split_once(':')?;
    (is_word(receiver, true) && is_word(method, false)).then_some((receiver, method, true))
}
