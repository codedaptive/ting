// codechi:test rit
use serde_json::{json, Value};

use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::project::test_project::TestProject;

use ::tool_node::handlers::node::{handle_node, handle_node_js_offset};

fn project(label: &str) -> TestProject {
    source_project(label, &[("src/a.rs", "one\ntwo\nthree\n")], &[], &[])
}

fn call(project: &TestProject, args: Value, offset: Option<f64>) -> String {
    let result = handle_node_js_offset(&project.open(), args.as_object().unwrap(), offset, None);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[test]
fn rit_infinity_is_reported_without_saturation() {
    let project = project("node-js-infinity");
    assert_eq!(call(&project, json!({"file": "src/a.rs"}), Some(f64::INFINITY)),
        "**src/a.rs** has 4 lines — offset Infinity is past the end. no other indexed file depends on it\n\nIndex: no revision write 1");
}

macro_rules! no_offset_test {
    ($name:ident, $offset:expr) => {
        #[test]
        fn $name() {
            let project = project(stringify!($name));
            let args = json!({"file": "src/a.rs"});
            let expected = handle_node(&project.open(), args.as_object().unwrap(), None);
            assert_eq!(call(&project, args, $offset), expected.content[0].text);
        }
    };
}

no_offset_test!(rit_nan_means_no_offset, Some(f64::NAN));
no_offset_test!(rit_zero_means_no_offset, Some(0.0));
no_offset_test!(rit_negative_means_no_offset, Some(-3.0));
no_offset_test!(rit_none_means_no_offset, None);

#[test]
fn rit_fractional_offset_reads_from_floor() {
    let project = project("node-js-fraction");
    let result = call(&project, json!({"file": "src/a.rs"}), Some(2.7));
    assert!(result.contains("\n\n2\ttwo\n3\tthree"), "{result}");
    assert!(!result.contains("\n1\t"), "{result}");
}

#[test]
fn rit_explicit_offset_overrides_map_offset() {
    let project = project("node-js-precedence");
    let result = call(&project, json!({"file": "src/a.rs", "offset": 99}), Some(2.0));
    assert!(result.contains("\n\n2\ttwo\n3\tthree"), "{result}");
}

#[test]
fn rit_absent_explicit_offset_overrides_map_offset() {
    let project = project("node-js-none-precedence");
    assert_eq!(call(&project, json!({"file": "src/a.rs", "offset": 99}), None),
        call(&project, json!({"file": "src/a.rs"}), None));
}
