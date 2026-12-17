// codechi:test zut
//! Each expected value follows Node's `path.extname(p).toLowerCase()` compared with `.dfm` and `.fmx`.

use super::is_form_path;

#[test]
fn form_extensions_in_any_case() {
    for path in ["Form.dfm", "src/Main.FMX", "a.b/Form.DfM", "x/a.b.Fmx", "..dfm"] {
        assert!(is_form_path(path), "{path}");
    }
}

#[test]
fn other_extensions_and_dot_files_are_source() {
    // `path.extname('.dfm')` is '' and `path.extname('dir.dfm/Unit')` is ''.
    for path in ["Unit.pas", ".dfm", "src/.fmx", "dir.dfm/Unit", "Form.dfm.bak", "Formdfm", "Form."] {
        assert!(!is_form_path(path), "{path}");
    }
}
