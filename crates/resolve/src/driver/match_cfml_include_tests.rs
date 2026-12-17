// codechi:test rit
//! A CFML include through `match_cfml_include`.

use super::match_cfml_include::match_cfml_include;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn file(id: &str, name: &str, path: &str, language: Language) -> Node {
    node(id, NodeKind::File, name, path, path, language, 1)
}

fn result(
    name: &str,
    from: &str,
    language: Language,
    kind: EdgeKind,
    nodes: Vec<Node>,
) -> Option<Option<(String, ResolvedBy, f64)>> {
    let reference = uref("caller", name, kind.into(), from, language, 1);
    match_cfml_include(&reference, &context_of(nodes))
        .map(|answer| answer.map(|r| (r.target_node_id, r.resolved_by, r.confidence)))
}

#[test]
fn zut_match_cfml_include_refuses_the_including_file() {
    let path = "app/views/wheels/wheels.cfm";
    assert_eq!(
        result(
            "../../wheels/public/wheels.cfm",
            path,
            Language::Cfml,
            EdgeKind::Imports,
            vec![file("self", "wheels.cfm", path, Language::Cfml)],
        ),
        Some(None),
    );
}

#[test]
fn zut_match_cfml_include_selects_the_same_directory_file_not_an_import() {
    let name = "formlistshared.cfm";
    assert_eq!(
        result(
            name,
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Imports,
            vec![
                node("decoy", NodeKind::Import, name, name, "app/core/report.cfc", Language::Cfml, 1),
                file("template", name, "app/core/formlistshared.cfm", Language::Cfml),
            ],
        ),
        Some(Some(("template".into(), ResolvedBy::FilePath, 0.85))),
    );
}

#[test]
fn zut_match_cfml_include_claims_a_missing_file_despite_a_symbol_decoy() {
    assert_eq!(
        result(
            "missing/helpers.cfm",
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Imports,
            vec![node("decoy", NodeKind::Import, "helpers.cfm", "missing/helpers.cfm", "app/core/report.cfc", Language::Cfml, 1)],
        ),
        Some(None),
    );
}

#[test]
fn zut_match_cfml_include_does_not_claim_a_colon_name_even_with_a_slash() {
    assert_eq!(
        result(
            "cfc:foo/bar.cfm",
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Imports,
            vec![file("decoy", "bar.cfm", "foo/bar.cfm", Language::Cfml)],
        ),
        None,
    );
}

#[test]
fn zut_match_cfml_include_does_not_claim_calls() {
    assert_eq!(
        result(
            "helpers.cfm",
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Calls,
            vec![file("decoy", "helpers.cfm", "app/core/helpers.cfm", Language::Cfml)],
        ),
        None,
    );
}

#[test]
fn zut_match_cfml_include_does_not_claim_javascript_imports() {
    assert_eq!(
        result(
            "lib/x.cfm",
            "app/main.js",
            Language::Javascript,
            EdgeKind::Imports,
            vec![file("decoy", "x.cfm", "lib/x.cfm", Language::Javascript)],
        ),
        None,
    );
}

#[test]
fn zut_match_cfml_include_claims_an_uppercase_extension() {
    assert_eq!(
        result(
            "Upper.CFM",
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Imports,
            vec![file("upper", "Upper.CFM", "app/core/Upper.CFM", Language::Cfml)],
        ),
        Some(Some(("upper".into(), ResolvedBy::FilePath, 0.85))),
    );
}

#[test]
fn zut_match_cfml_include_claims_cfscript_imports() {
    assert_eq!(
        result(
            "helpers.cfm",
            "app/core/report.cfc",
            Language::Cfscript,
            EdgeKind::Imports,
            vec![file("template", "helpers.cfm", "app/core/helpers.cfm", Language::Cfml)],
        ),
        Some(Some(("template".into(), ResolvedBy::FilePath, 0.85))),
    );
}

#[test]
fn zut_match_cfml_include_applies_the_language_gate() {
    assert_eq!(
        result(
            "helpers.cfm",
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Imports,
            vec![file("foreign", "helpers.cfm", "app/core/helpers.cfm", Language::Python)],
        ),
        Some(None),
    );
}

#[test]
fn zut_match_cfml_include_claims_slash_and_backslash_paths_without_extensions() {
    for name in ["missing/helpers", "missing\\helpers"] {
        assert_eq!(
            result(
                name,
                "app/core/report.cfc",
                Language::Cfml,
                EdgeKind::Imports,
                vec![node("decoy", NodeKind::Import, name, name, "app/core/report.cfc", Language::Cfml, 1)],
            ),
            Some(None),
            "{name}",
        );
    }
}

#[test]
fn zut_match_cfml_include_claims_each_trimmed_template_extension() {
    for name in [" x.cfm ", " x.cfml ", " x.cfc ", " x.cfs "] {
        assert_eq!(
            result(
                name,
                "app/core/report.cfc",
                Language::Cfml,
                EdgeKind::Imports,
                vec![node("decoy", NodeKind::Import, name, name, "app/core/report.cfc", Language::Cfml, 1)],
            ),
            Some(None),
            "{name}",
        );
    }
}

#[test]
fn zut_match_cfml_include_does_not_claim_an_ordinary_component_name() {
    assert_eq!(
        result(
            "com.example.Widget",
            "app/core/report.cfc",
            Language::Cfml,
            EdgeKind::Imports,
            vec![node("decoy", NodeKind::Import, "com.example.Widget", "com.example.Widget", "app/core/report.cfc", Language::Cfml, 1)],
        ),
        None,
    );
}
