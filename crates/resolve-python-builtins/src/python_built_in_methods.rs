//! Method names of Python's built-in collections, strings and files.

/// The method names of Python's built-in collections, strings and files (fork `PYTHON_BUILT_IN_METHODS`,
/// index.ts:154-162): a dotted call of one (`items.append`, `f.write`) is taken for the runtime's unless the receiver
/// reads as a project class or a project module the file imports (`is_python_built_in_dropped_call`).
pub(crate) const PYTHON_BUILT_IN_METHODS: [&str; 45] = [
    "append", "extend", "insert", "remove", "pop", "clear", "sort", "reverse", "copy",
    "update", "keys", "values", "items", "get",
    "add", "discard", "union", "intersection", "difference",
    "split", "join", "strip", "lstrip", "rstrip", "replace", "lower", "upper",
    "startswith", "endswith", "find", "index", "count", "encode", "decode",
    "format", "isdigit", "isalpha", "isalnum",
    "read", "write", "readline", "readlines", "close", "flush", "seek",
];
