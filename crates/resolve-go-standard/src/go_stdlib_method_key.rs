//! `go_stdlib_method_key`: `go_method_key` for a method of a standard-library type (fork 4fdda779,
//! callback-synthesizer.ts:895-902, `goStdlibMethodKey`).

use crate::go_method_key::GO_EXPORTED_NAME;

/// The method's name when it is exported; otherwise `std:<import path>\0<name>` (`testing.TB`'s `private`), spelled
/// so it is no directory of the project's. A `None` import path (the predeclared `error`) reads as `""`.
pub fn go_stdlib_method_key(import_path: Option<&str>, name: &str) -> String {
    if GO_EXPORTED_NAME.as_ref().is_ok_and(|r| r.is_match(name)) {
        return name.to_string();
    }
    format!("std:{}\0{name}", import_path.unwrap_or_default())
}
