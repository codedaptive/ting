// codechi:test zit
//! `common_js_default_export`: what `module.exports = ...` binds or forwards.

use super::common_js_default::CommonJsDefault;
use super::common_js_default_export::common_js_default_export;
use super::test_fixture::project;

fn read(src: &str) -> Option<CommonJsDefault> {
    common_js_default_export("a.js", &project(&[("a.js", src)], vec![]))
}

#[test]
fn a_forwarded_module_a_named_function_a_class_and_a_name() {
    assert_eq!(
        read("module.exports = require('./lib/express');\n"),
        Some(CommonJsDefault::Source("./lib/express".into()))
    );
    assert_eq!(
        read("module.exports = function create(a) {};\n"),
        Some(CommonJsDefault::Name("create".into()))
    );
    assert_eq!(
        read("module.exports = class Router {};\n"),
        Some(CommonJsDefault::Name("Router".into()))
    );
    assert_eq!(
        read("module.exports = createApplication;\n"),
        Some(CommonJsDefault::Name("createApplication".into()))
    );
    assert_eq!(
        read("var app = 1;\nexports = module.exports = app;\n"),
        Some(CommonJsDefault::Name("app".into()))
    );
}

#[test]
fn an_object_a_call_or_no_assignment_binds_nothing() {
    assert_eq!(read("module.exports = { a: 1 };\n"), None);
    assert_eq!(read("module.exports = make();\n"), None);
    assert_eq!(read("exports.a = 1;\n"), None);
}

#[test]
fn only_script_files_are_read() {
    let ctx = project(&[("a.json", "module.exports = x;\n")], vec![]);
    assert_eq!(common_js_default_export("a.json", &ctx), None);
}
