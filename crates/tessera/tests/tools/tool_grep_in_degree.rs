// codechi:test rit
use ::tool_grep::grep::group::in_degree;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};

fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        line,
        metadata: None,
        column: None,
        provenance: None,
    }
}

fn synthesized_edge(source: &str, target: &str, kind: EdgeKind, metadata: Value) -> Edge {
    Edge {
        metadata: metadata.as_object().cloned(),
        ..edge(source, target, kind, None)
    }
}

macro_rules! type_use_degree_rows {
    ($($name:ident: $metadata:expr => $questionable:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let target = node("target", NodeKind::Class, "a.ts", Language::Typescript);
            let source = node("source", NodeKind::Function, "b.ts", Language::Typescript);
            let edge = synthesized_edge("source", "target", EdgeKind::References, $metadata);
            let p = TestProject::with_rows("type-use-degree", &[target.clone(), source], &[edge], &[], false);
            let project = p.open();
            let counts = in_degree(project.graph().store(), &target).unwrap();
            assert_eq!((counts.all, counts.questionable), (1, $questionable));
        }
    )+};
}

type_use_degree_rows!(
    zit_type_use_degree_fuzzy: json!({"resolvedBy":"fuzzy", "confidence":0.5, "typeQualified":true}) => 1,
    zit_type_use_degree_plain: json!({"resolvedBy":"fuzzy", "confidence":0.5}) => 0,
);

#[test]
fn rit_missing_callers_are_not_same_file_and_name_only_non_calls_are_questionable() {
    let target = node("target", NodeKind::Function, "a.ts", Language::Typescript);
    let same = node("same", NodeKind::Function, "a.ts", Language::Typescript);
    let fuzzy = node("fuzzy", NodeKind::Function, "a.ts", Language::Typescript);
    let instance = node("instance", NodeKind::Function, "b.ts", Language::Typescript);
    let edges = [
        synthesized_edge(
            "missing",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
        ),
        synthesized_edge(
            "same",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
        ),
        synthesized_edge(
            "fuzzy",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"fuzzy"}),
        ),
        synthesized_edge(
            "instance",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method", "confidence":0.3}),
        ),
        synthesized_edge(
            "missing",
            "target",
            EdgeKind::References,
            json!({"resolvedBy":"fuzzy"}),
        ),
        synthesized_edge(
            "missing",
            "target",
            EdgeKind::Imports,
            json!({"resolvedBy":"exact-match"}),
        ),
        synthesized_edge(
            "missing",
            "target",
            EdgeKind::Extends,
            json!({"resolvedBy":"fuzzy"}),
        ),
        synthesized_edge(
            "missing",
            "target",
            EdgeKind::Implements,
            json!({"resolvedBy":"fuzzy"}),
        ),
    ];
    let p = TestProject::with_rows(
        "grep-degree-missing",
        &[target.clone(), same, fuzzy, instance],
        &edges,
        &[],
        false,
    );
    let project = p.open();
    let counts = in_degree(project.graph().store(), &target).unwrap();
    assert_eq!(counts.all, 8);
    assert_eq!(counts.questionable, 7);
}

#[test]
fn rit_counts_all_five_edge_kinds_and_identifies_questionable_calls() {
    let target = node("target", NodeKind::Function, "a.ts", Language::Typescript);
    let same = node("same", NodeKind::Function, "a.ts", Language::Typescript);
    let other = node("other", NodeKind::Function, "b.ts", Language::Typescript);
    let fuzzy = node("fuzzy", NodeKind::Function, "a.ts", Language::Typescript);
    let edges = [
        synthesized_edge(
            "same",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
        ),
        synthesized_edge(
            "other",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
        ),
        synthesized_edge(
            "fuzzy",
            "target",
            EdgeKind::Calls,
            json!({"resolvedBy":"fuzzy"}),
        ),
        edge("other", "target", EdgeKind::References, None),
        edge("other", "target", EdgeKind::Imports, None),
        edge("other", "target", EdgeKind::Implements, None),
        edge("other", "target", EdgeKind::Extends, None),
    ];
    let p = TestProject::with_rows(
        "grep-degree",
        &[target.clone(), same, other, fuzzy],
        &edges,
        &[],
        false,
    );
    let project = p.open();
    let counts = in_degree(project.graph().store(), &target).unwrap();
    assert_eq!(counts.all, 7);
    assert_eq!(counts.questionable, 2);
}
