//! `go_method_key`: what a Go method matches an interface's method by (fork 4fdda779,
//! callback-synthesizer.ts:880-894, `GO_EXPORTED_NAME` and `goMethodKey`).

use std::sync::LazyLock;

use regex::Regex;
use shared_model::Node;

// An exported Go identifier starts with an upper-case letter in Unicode's sense (category Lu, as Go's
// `unicode.IsUpper`); `char::is_uppercase` also counts Other_Uppercase, so the category is matched instead.
// Shared with `go_stdlib_method_key`. A compile error reads every name as unexported.
pub(crate) static GO_EXPORTED_NAME: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"^\p{Lu}"));

/// The method's name when it is exported; otherwise its package and name, `<dir>\0<name>`, where the package is the
/// directory of the method's own file (`\` read as `/`, `""` for a file at the root). Go makes the `refresh` of
/// discovery/hetzner and the one of discovery/aws two different methods, so neither satisfies the other's interface;
/// a method that embedding promotes keeps the package of the type declaring it.
pub fn go_method_key(m: &Node) -> String {
    if GO_EXPORTED_NAME.as_ref().is_ok_and(|r| r.is_match(&m.name)) {
        return m.name.clone();
    }
    let file = m.file_path.replace('\\', "/");
    let dir = file.rfind('/').map_or("", |i| &file[..i]);
    format!("{dir}\0{}", m.name)
}
