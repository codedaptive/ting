//! `python_std_method_name`: is a name one of Python's dict, list, set, str, file or `re` methods?

/// The fork's `PYTHON_STD_METHODS` (name-matcher.ts:6732-6739). On an untyped receiver (`options.setdefault(…)`,
/// `d.copy()`) such a call is the built-in type's, so a by-name guess needs the receiver to name the method's owner.
pub(crate) fn python_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "get" | "setdefault" | "pop" | "popitem" | "update" | "items" | "keys" | "values" | "copy" | "clear"
            | "append" | "extend" | "insert" | "remove" | "index" | "count" | "sort" | "reverse" | "add" | "discard"
            | "union" | "intersection" | "difference" | "split" | "rsplit" | "join" | "strip" | "lstrip" | "rstrip"
            | "replace" | "startswith" | "endswith" | "lower" | "upper" | "format" | "encode" | "decode" | "find"
            | "rfind" | "splitlines" | "read" | "readline" | "readlines" | "write" | "writelines" | "close" | "seek"
            | "flush" | "group" | "groups" | "match" | "search" | "sub" | "findall" | "fullmatch"
    )
}
