// codechi:test zut
use super::{catch_up_over_move, layer_file_stand_in::LayerFileStandIn, MoveInputs, MoveOutcome};
use super::{layer_file_stand_in::LayerWrite::*, SourcedEdge};
use resolve::DefinitionReach;
use shared::Language::{Go, Java, Python, Ruby, Rust, Scala};
use shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind};
use std::collections::BTreeSet;
use store::layer_file::{HeldPath, LayerBelow, LayerHides, LayerIdentity, NodePair};
use store::layer_file::{EdgeOverride, OverrideCause, ReferenceOverride};
use store::{EdgeKey, LayerSearchTotals, ReferenceKey, SearchTotals};

pub(super) fn node(id: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: "run".into(),
        qualified_name: "run".into(),
        file_path: "run.rs".into(),
        language: Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn edge(target: &str) -> EdgeKey {
    EdgeKey {
        source: "caller".into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        line: Some(4),
        col: Some(1),
    }
}

fn held_edge(target: &str) -> SourcedEdge {
    SourcedEdge {
        file: "call.rs".into(),
        language: Rust,
        edge: Edge {
        source: "caller".into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        line: Some(4),
        column: Some(1),
        metadata: Some([("refName".into(), "run".into())].into_iter().collect()),
        provenance: None,
        },
    }
}

#[test]
fn catch_up_selects_the_outcome_and_only_writes_what_it_owes() {
    let parent = LayerBelow {
        depth: 1,
        identity: "base-1".into(),
        commit: "abc".into(),
        scope_digest: "scope".into(),
    };
    let reach = DefinitionReach {
        target_names: ["target".into()].into(),
        parked_keys: ["parked".into()].into(),
        unknown: [Scala].into(),
    };
    let moved = BTreeSet::from(["run.rs".to_string()]);
    let record = || Below(vec![LayerBelow { identity: "base-2".into(), ..parent.clone() }]);
    let empty = || Paths(vec![], vec![], vec![]);
    let keep = || Paths(vec!["run.rs".into()], vec![HeldPath {
        path: "run.rs".into(), blob_id: Some("own".into()),
    }], vec![]);
    let pair = |id: &str| Pairs("run.rs".into(), vec![NodePair {
        layer_node_id: id.into(), base_node_id: "new".into(),
    }]);
    let totals = |documents, tokens| Totals(LayerSearchTotals {
        own: SearchTotals { documents: 1, tokens: 3 },
        hidden: SearchTotals { documents, tokens },
    });
    let drop_source = || DropHidden(vec![EdgeKey { source: "old".into(), ..edge("caller") }]);
    let drop_reference = |name: &str| DropReferences(vec![ReferenceKey {
        from_node_id: "old".into(), reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls), line: 1, col: 2,
    }]);
    for (case, revision, scope, paths, held, hidden, expected, log) in [
        ("same", 1, "scope", None, false, false, "current", vec![]),
        ("gone", 2, "scope", None, false, false, "build", vec![]),
        ("scope", 2, "changed", Some(&moved), false, false, "build", vec![]),
        ("nonempty reach without moved reference", 2, "scope", Some(&moved), false, false, "recorded",
            vec![record()]),
        ("moved target", 2, "scope", Some(&moved), false, false, "reached",
            vec![Begin, empty()]),
        ("moved layer definition reference", 2, "scope", Some(&moved), false, false, "recorded",
            vec![record()]),
        ("moved parked outside reach", 2, "scope", Some(&moved), false, false, "recorded",
            vec![record()]),
        ("moved parked in reach", 2, "scope", Some(&moved), false, false, "reached",
            vec![Begin, empty()]),
        ("unknown config", 2, "scope", Some(&moved), false, false, "reached",
            vec![Begin, empty()]),
        ("resolution sets", 2, "scope", Some(&moved), true, false, "reached",
            vec![Begin, keep(), pair("own"), totals(1, 3), Causes(vec![OverrideCause::Name("left".into()), OverrideCause::ModuleConfigurationFile("go.mod".into())])]),
        ("held", 2, "scope", Some(&moved), true, false, "reached",
            vec![Begin, keep(), pair("own"), totals(1, 3)]),
        ("hidden", 2, "scope", Some(&moved), false, true, "reached",
            vec![Begin, MoveHidden(vec![(edge("old"), edge("new"))]), empty()]),
        ("moved source", 2, "scope", Some(&moved), false, false, "reached",
            vec![Begin, drop_source(), drop_reference("target"), empty()]),
        ("dropped reference name", 2, "scope", Some(&moved), false, false, "reached",
            vec![Begin, drop_source(), drop_reference("foo"), empty()]),
        ("held targets", 2,"scope", Some(&moved), false, false, "reached",
            vec![Begin, MoveOwn(vec![(edge("old"), edge("new"))]), DropOwn(vec![edge("removed")]), empty()]),
        ("ordered", 2, "scope", Some(&moved), false, true, "reached", vec![
            Begin, drop_source(), drop_reference("target"),
            MoveHidden(vec![(edge("old"), edge("new"))]), DropHidden(vec![edge("removed")]),
            MoveOwn(vec![(edge("old"), edge("new"))]), DropOwn(vec![edge("removed")]),
            keep(), pair("new"), totals(2, 6),
        ]),
    ] {
        let mut hidden_edges = if hidden { vec![edge("old")] } else { vec![] };
        let mut references = vec![];
        if matches!(case, "moved source" | "dropped reference name" | "ordered") {
            let name = if case == "dropped reference name" { "foo" } else { "target" };
            hidden_edges.push(EdgeKey { source: "old".into(), ..edge("caller") });
            references.push(ReferenceOverride {
                hidden: ReferenceKey {
                    from_node_id: "old".into(),
                    reference_name: name.into(),
                    reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
                    line: 1,
                    col: 2,
                },
                causes: [OverrideCause::Name(name.into())].into(),
            });
        }
        if case == "ordered" {
            hidden_edges.push(edge("removed"));
        }
        let held_edges = match case {
            "held targets" | "ordered" => vec![held_edge("old"), held_edge("removed")],
            _ => vec![],
        };
        let before = |_: &str| match case {
            "held targets" | "ordered" => vec![node("old", 1), Node {
                name: "removed".into(), qualified_name: "removed".into(), ..node("removed", 5)
            }],
            _ => vec![node("old", 1)],
        };
        let layer = LayerFileStandIn {
            identity: LayerIdentity { recorded: None, content_revision: 0 },
            below: vec![parent.clone()],
            held: if held {
                vec![HeldPath { path: "run.rs".into(), blob_id: Some("own".into()) }]
            } else { vec![] },
            hides: LayerHides {
                held_paths: if held { vec!["run.rs".into()] } else { vec![] },
                tombstones: vec![],
                pairs: if held {
                    vec![NodePair { layer_node_id: "own".into(), base_node_id: "old".into() }]
                } else { vec![] },
                hidden_edges: hidden_edges.clone(),
                hidden_references: references.iter().map(|r| r.hidden.clone()).collect(),
            },
            edges: hidden_edges.into_iter().map(|hidden| EdgeOverride {
                hidden,
                causes: [OverrideCause::Name("target".into())].into(),
            }).collect(),
            references,
            log: Default::default(),
        };
        let moved_reference_names = match case {
            "moved target" => ["target".into()].into(),
            "moved layer definition reference" => ["defined".into()].into(),
            _ => BTreeSet::new(),
        };
        let mut inputs = MoveInputs {
            below_now: &[LayerBelow {
                identity: format!("base-{revision}"),
                scope_digest: scope.into(),
                ..parent.clone()
            }],
            moved: paths,
            own_blob: &|_| Some(if held || case == "ordered" { "own" } else { "new" }.into()),
            below_blob: &|_| Some("new".into()),
            nodes_below_then: &before,
            nodes_below_now: &|_| {
                let mut nodes = vec![node("new", 2)];
                if case == "ordered" {
                    nodes.push(Node { name: "extra".into(), qualified_name: "extra".into(), ..node("extra", 7) });
                }
                nodes
            },
            layer_nodes_before: &|path| if held { vec![node("own", 3)] } else { before(path) },
            layer_nodes_after: &|_| vec![if held { node("own", 3) } else { node("new", 2) }],
            node_file: &|id| Some(if id == "caller" { "call.rs" } else { "run.rs" }.into()),
            begin: &|| {
                layer.log.borrow_mut().push(Begin);
                Ok(())
            },
            hidden_edge_then: &|key| {
                assert_eq!(key, &edge("removed"));
                Ok(SourcedEdge { file: "base.go".into(), language: Go, ..held_edge("removed") })
            },
            edges_below_now_into: &|ids| {
                assert_eq!(ids, ["extra"]);
                Ok(vec![held_edge("extra"), SourcedEdge {
                    file: "run.rs".into(), ..held_edge("extra")
                }])
            },
            held_edges: &held_edges,
            delta_below: &BTreeSet::new(),
            reach: &reach,
            layer_delta_before: &BTreeSet::new(),
            layer_delta_after: &BTreeSet::new(),
            moved_parked_keys: match case {
                "moved parked in reach" => ["parked".into()].into(),
                "moved parked outside reach" => ["other".into()].into(),
                _ => BTreeSet::new(),
            },
            moved_reference_names: &moved_reference_names,
            layer_view_changed_definition_names: &BTreeSet::new(),
            layer_view_changed_config_languages: &BTreeSet::new(),
            layer_reference_names: &BTreeSet::new(),
            reference_languages: &BTreeSet::new(),
            config_languages_moved: &BTreeSet::new(),
            config_languages_before: &BTreeSet::new(),
            config_languages_after: &BTreeSet::new(),
            config_files_before: &BTreeSet::new(),
            config_files_after: &BTreeSet::new(),
        };
        let unknown = [Scala].into();
        if case == "unknown config" {
            inputs.config_languages_moved = &unknown;
        }
        let resolution = MoveInputs {
            moved_parked_keys: BTreeSet::new(),
            delta_below: &["below".into()].into(),
            layer_delta_before: &["left".into(), "same".into()].into(),
            layer_delta_after: &["entered".into(), "same".into()].into(),
            layer_reference_names: &["own".into(), "unchanged".into()].into(),
            layer_view_changed_definition_names: &["own".into(), "unused".into()].into(),
            config_languages_moved: &[Rust].into(),
            config_languages_before: &[Go, Ruby].into(),
            config_languages_after: &[Java, Ruby].into(),
            config_files_before: &["go.mod".into(), "Gemfile".into()].into(),
            config_files_after: &["pom.xml".into(), "Gemfile".into()].into(),
            layer_view_changed_config_languages: &[Python].into(),
            ..inputs
        };
        let inputs = if case == "resolution sets" { resolution } else { inputs };
        let actual = match catch_up_over_move(&layer, &layer, &inputs).unwrap() {
            MoveOutcome::Current => "current",
            MoveOutcome::BuildAgain => "build",
            MoveOutcome::Recorded => "recorded",
            MoveOutcome::Reached(work) => {
                assert_eq!(work.record_last, [LayerBelow {
                    depth: 1,
                    identity: "base-2".into(),
                    commit: "abc".into(),
                    scope_digest: "scope".into(),
                }], "{case}");
                if case == "resolution sets" {
                    assert_eq!(work.resolve_names, BTreeSet::from([
                        "below".into(), "left".into(), "entered".into(), "own".into(), "target".into(),
                    ]));
                    assert_eq!(work.resolve_languages, BTreeSet::from([Rust, Go, Java, Python, Scala]));
                    assert_eq!(work.causes_left, [
                        store::layer_file::OverrideCause::Name("left".into()),
                        store::layer_file::OverrideCause::ModuleConfigurationFile("go.mod".into()),
                    ]);
                } else {
                    let names: &[&str] = match case {
                        "dropped reference name" => &["foo", "target"],
                        _ => &["target"],
                    };
                    let names: BTreeSet<String> = names.iter().map(|name| name.to_string()).collect();
                    assert_eq!(work.resolve_names, names, "{case}");
                    assert_eq!(work.resolve_languages, BTreeSet::from([Scala]), "{case}");
                }
                if matches!(case, "held targets" | "ordered") {
                    assert_eq!(work.key_moves.moved_held, [(edge("old"), edge("new"))], "{case}");
                    assert_eq!(work.edges_back, [held_edge("removed")], "{case}");
                } else {
                    assert!(work.edges_back.is_empty(), "{case}");
                }
                if case == "ordered" {
                    assert_eq!(work.key_moves.dropped_overrides, [edge("removed")]);
                    assert_eq!(work.hidden_back, [SourcedEdge {
                        file: "base.go".into(), language: Go, ..held_edge("removed")
                    }]);
                    assert_eq!(work.unpaired_incoming, [held_edge("extra")]);
                } else {
                    assert!(work.hidden_back.is_empty(), "{case}");
                    assert!(work.unpaired_incoming.is_empty(), "{case}");
                }
                if hidden {
                    assert_eq!(work.key_moves.moved_hidden, [(edge("old"), edge("new"))], "{case}");
                }
                "reached"
            }
        };
        assert_eq!(actual, expected, "{case}");
        assert_eq!(layer.log.into_inner(), log, "{case}");
    }
}
