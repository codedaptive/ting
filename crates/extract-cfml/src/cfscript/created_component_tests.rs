// codechi:test rit
//! The component a `createObject(…)` call makes, by each argument form.

use super::created_component;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_created_component_reads_positional_one_argument_and_named_forms() {
    for (source, expected) in [
        ("createObject(\"component\", \"a.b.Batch\");", Some("a.b.Batch")),
        ("CreateObject('Component', 'contenscms.core.queue.jobrunner');", Some("contenscms.core.queue.jobrunner")),
        ("createObject(\"contenscms.core.queue.jobrunner\");", Some("contenscms.core.queue.jobrunner")),
        ("createObject(type=\"component\", component=\"x.Y\");", Some("x.Y")),
        ("createObject(component=\"x.Y\");", Some("x.Y")),
    ] {
        let got = with_first(source, "call_expression", |n, s| created_component(n, &WalkSource::utf8(s)));
        assert_eq!(got.as_deref(), expected, "{source}");
    }
}

#[test]
fn zut_created_component_refuses_other_types_runtime_names_and_other_calls() {
    for source in [
        "createObject(\"java\", \"java.util.HashMap\");",
        "createObject(\"component\", \"#variables.root#.batchcontext\");",
        "createObject(type=\"java\", component=\"x.Y\");",
        "createObject(type=kind, component=\"x.Y\");",
        "createObject(variables.kind, \"x.Y\");",
        "createObject();",
        "make(\"component\", \"x.Y\");",
        "obj.createObject(\"component\", \"x.Y\");",
    ] {
        assert_eq!(with_first(source, "call_expression", |n, s| created_component(n, &WalkSource::utf8(s))), None, "{source}");
    }
}
