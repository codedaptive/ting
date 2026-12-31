// codechi:test rit
//! `resolve_cfml_component_path`: the relative and dotted forms, the root-component rule, the test-suite skip and ties.

use super::cfml_component_path::resolve_cfml_component_path;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

/// A component node whose id is its file path.
fn component(file: &str) -> Node {
    let name = file.rsplit('/').next().unwrap().split('.').next().unwrap();
    node(file, NodeKind::Class, name, &format!("{file}::{name}"), file, Language::Cfml, 1)
}

#[test]
fn zut_resolve_cfml_component_path() {
    let fw = Some(("framework/one.cfc", ResolvedBy::QualifiedName, 0.9));
    let cases: [(&str, &str, &str, &[&str], Option<(&str, ResolvedBy, f64)>); 11] = [
        ("dotted path scores the folder", "Application.cfc", "framework.one", &["other/one.cfc", "framework/one.cfc"], fw),
        ("folder compared without case", "Application.cfc", "Framework.one", &["framework/one.cfc"], fw),
        ("relative path with .cfc and other case", "app/x.cfc", "Sub/Thing.CFC", &["app/sub/Thing.cfc"],
            Some(("app/sub/Thing.cfc",ResolvedBy::FilePath, 0.95))),
        ("relative path names no file", "examples/sub/app.cfc", "../base", &["other/base.cfc"], None),
        ("relative path above the root", "app.cfc", "../base", &["base.cfc"], None),
        ("root component by the mapping", "app/x.cfc", "wheels.JobWorker", &["JobWorker.cfc"],
            Some(("JobWorker.cfc", ResolvedBy::QualifiedName, 0.8))),
        ("folder outranks a root component", "app/x.cfc", "wheels.JobWorker", &["JobWorker.cfc", "wheels/JobWorker.cfc"],
            Some(("wheels/JobWorker.cfc", ResolvedBy::QualifiedName, 0.9))),
        ("a test may name a suite's component", "tests/x/MyTest.cfc", "unit.helper.Fixture", &["tests/unit/helper/Fixture.cfc"],
            Some(("tests/unit/helper/Fixture.cfc", ResolvedBy::QualifiedName, 0.9))),
        ("a test's tie goes past the suite", "tests/x/MyTest.cfc", "core.basecore", &["tests/core/basecore.cfc", "contens/core/basecore.cfc"],
            Some(("contens/core/basecore.cfc", ResolvedBy::QualifiedName, 0.9))),
        ("tie names nothing", "handlers/Main.cfc", "models.User", &["a/models/User.cfc", "b/models/User.cfc"], None),
        ("no corroborating folder", "tests/MyTest.cfc", "mxunit.framework.TestCase", &["lib/TestCase.cfc"], None),
    ];
    for (case, from, name, files, expected) in cases {
        let ctx = context_of(files.iter().map(|f| component(f)).collect());
        let r = uref("caller", name, EdgeKind::Extends.into(), from, Language::Cfml, 1);
        let got = resolve_cfml_component_path(&r, &ctx).map(|found| (found.target_node_id, found.resolved_by, found.confidence));
        assert_eq!(got, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{case}");
    }
}
