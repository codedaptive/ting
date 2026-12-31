// codechi:test zit
use super::is_minified_content;

fn bundle() -> String {
    (0..300).map(|i| format!("function f{i}(e){{return n(e,{i})+t(e)}}")).collect::<Vec<_>>().join(";")
}

#[test]
fn recognizes_a_minified_script_by_its_enormous_code_lines() {
    assert!(is_minified_content("docs/assets/bundle.js", &bundle()));
    assert!(is_minified_content("site/app.mjs", &bundle()));
    assert!(is_minified_content("site/app.CJS", &bundle()));
}

#[test]
fn recognizes_a_readable_webpack_build_by_its_module_loader() {
    let webpack = format!(
        "/*! lib */\n(function(modules) {{\n  function __webpack_require__(moduleId) {{\n    return modules[moduleId];\n  }}\n{}}})([]);\n",
        "  var x = 1;\n".repeat(400)
    );
    assert!(is_minified_content("assets/js/syntaxhighlighter.js", &webpack));
}

#[test]
fn leaves_an_ordinary_file_with_one_long_string_literal_alone() {
    let fixture = [
        "export function decode(input) {".to_string(),
        "  return atob(input);".to_string(),
        "}".to_string(),
        format!("export const LOGO = \"{}\";", "QUJD".repeat(4000)),
        "export function size() { return LOGO.length; }".to_string(),
    ]
    .join("\n");
    assert!(!is_minified_content("src/logo.js", &fixture));
}

#[test]
fn leaves_hand_written_code_typescript_and_short_files_alone() {
    let code = (0..400).map(|i| format!("export function f{i}(e) {{\n  return e + {i};\n}}")).collect::<Vec<_>>().join("\n");
    assert!(!is_minified_content("src/code.js", &code));
    assert!(!is_minified_content("src/bundle.ts", &bundle()));
    assert!(!is_minified_content("src/tiny.js", "function n(e){return e};function t(e){return n(e)}"));
}
