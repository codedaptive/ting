//! `go_stdlib_methods`: the methods of a standard-library type, or of the predeclared `error` (fork 4fdda779,
//! go-stdlib-methods.ts:227-254, `GO_ERROR_METHODS` and `goStdlibMethods`).

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::go_stdlib_table::GO_STDLIB_TABLE;

type Methods = &'static [(&'static str, &'static str)];

/// `error`, the one predeclared type with a method.
const GO_ERROR_METHODS: Methods = &[("Error", "0/1")];

// The table parsed once, by import path, then type name; each entry's `name:params/results` split at its `:`.
static PARSED: LazyLock<HashMap<&str, HashMap<&str, Vec<(&str, &str)>>>> = LazyLock::new(|| {
    let mut parsed: HashMap<&str, HashMap<&str, Vec<(&str, &str)>>> = HashMap::new();
    for (path, name, methods) in GO_STDLIB_TABLE.iter().flat_map(|group| group.iter()) {
        let methods = methods.split(' ').filter_map(|m| m.split_once(':')).collect();
        parsed.entry(*path).or_default().insert(*name, methods);
    }
    parsed
});

/// The methods of the standard-library type `type_name` that the package at `import_path` declares, each as
/// `(name, "params/results")` in the table's order; with no import path, those of the predeclared `error`. `None`
/// for a type the table does not know.
pub fn go_stdlib_methods(import_path: Option<&str>, type_name: &str) -> Option<Methods> {
    let Some(path) = import_path else {
        return (type_name == "error").then_some(GO_ERROR_METHODS);
    };
    PARSED.get(path)?.get(type_name).map(Vec::as_slice)
}
