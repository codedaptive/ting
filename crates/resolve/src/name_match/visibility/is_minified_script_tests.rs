// codechi:test rit
//! Which scripts are minified (fork `isMinifiedScript`, minified-call-targets.test.ts's two files).

use super::is_minified_script::is_minified_script;
use ::resolve_base::test_support::disk_context;

/// The fork test's `bundle.js`: 120 one-line functions in one IIFE, the line written four times.
fn bundle() -> String {
    let functions: Vec<String> = (0..120)
        .map(|i| format!("function f{i}(e,t){{return e+t+{i}}}"))
        .collect();
    format!(
        "!function(){{{};function u(e){{return f1(e,2)}}}}();\n",
        functions.join(";")
    )
    .repeat(4)
}

#[test]
fn a_script_named_min_is_one_whatever_its_text() {
    let ctx = disk_context(&[(
        "static/js/vendor.min.js",
        "function $(e){return document.querySelector(e)}\n".into(),
    )]);
    assert!(is_minified_script("static/js/vendor.min.js", &ctx));
    assert!(is_minified_script("static/js/VENDOR-MIN.MJS", &ctx));
}

#[test]
fn a_script_of_a_few_enormous_lines_is_one() {
    let ctx = disk_context(&[("static/js/bundle.js", bundle())]);
    assert!(is_minified_script("static/js/bundle.js", &ctx));
}

#[test]
fn a_hand_written_script_or_another_language_is_none() {
    let ctx = disk_context(&[
        (
            "static/js/app.js",
            "function init() {\n  u(\"x\");\n}\n".into(),
        ),
        ("static/js/bundle.min.ts", bundle()),
    ]);
    assert!(!is_minified_script("static/js/app.js", &ctx));
    assert!(!is_minified_script("static/js/bundle.min.ts", &ctx));
    assert!(!is_minified_script("static/js/missing.js", &ctx));
}
