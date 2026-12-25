// codechi:test zit
use crate::support::layer_script::LayerScript;
use crate::support::write;
use ::index::{sync_paths, NoSearchSink};
use ::shared::{EdgeKind, ReferenceKind};
use ::watcher::ChangeSet;

fn layer_edit_hides_edges_below(case: &str, replacement: &str, moved: bool) {
    let s = LayerScript::new(case, &[
        ("lib.rs", "mod call;\nmod run;\n"),
        ("call.rs", "use crate::run::run;\npub fn caller() { run(); }\n"),
        ("run.rs", "pub fn run() {}\n"),
    ]);
    let root_run = s.base.nodes_by_name("run").unwrap();
    let root_caller = s.base.nodes_by_name("caller").unwrap();
    assert_eq!(root_run.len(), 1, "{case}: root run");
    assert_eq!(root_caller.len(), 1, "{case}: root caller");
    assert_eq!(s.base.edges_out_of(&[&root_caller[0].id], &[EdgeKind::Calls]).unwrap().iter()
        .filter(|edge| edge.target == root_run[0].id).count(), 1, "{case}: root caller -> run");

    write(&s.zone, "run.rs", "pub fn run() { let _value = 1; }\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    let old = zone.nodes_by_name("run").unwrap();
    assert_eq!(old.len(), 1, "{case}");
    let old_id = old[0].id.clone();
    let caller = zone.nodes_by_name("caller").unwrap();
    assert_eq!(caller.len(), 1, "{case}");
    let caller_id = caller[0].id.clone();
    assert_eq!(zone.edges_out_of(&[&caller_id], &[EdgeKind::Calls]).unwrap().iter()
        .filter(|edge| edge.target == old_id).count(), 1, "{case}");
    write(&s.zone, "run.rs", replacement);
    s.commit(&s.zone);
    let changes = ChangeSet { changed: vec!["run.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&s.zone, &zone, &changes, &LayerScript::options(&s.vcs), None, &mut NoSearchSink,
        &mut |_| {}, None).unwrap();
    assert!(result.success, "{case}: {result:?}");
    let calls = zone.edges_out_of(&[&caller_id], &[EdgeKind::Calls]).unwrap();
    assert!(calls.iter().all(|edge| edge.target != old_id), "{case}: {calls:?}");
    let nodes = zone.nodes_by_name("run").unwrap();
    if moved {
        assert_eq!(nodes.len(), 1, "{case}");
        assert_eq!(nodes[0].file_path, "run.rs", "{case}");
        assert_ne!(nodes[0].id, old_id, "{case}");
        assert_eq!(calls.len(), 1, "{case}: {calls:?}");
        assert_eq!(calls[0].target, nodes[0].id, "{case}");
    } else {
        assert!(nodes.is_empty(), "{case}");
        assert!(calls.is_empty(), "{case}: {calls:?}");
        let references = zone.references_from_nodes(&[&caller_id], &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        assert_eq!(references.iter().filter(|reference| reference.reference_name == "run").count(), 1, "{case}");
    }
    let cold = s.cold(&s.zone);
    let parked_below = s.base.failed_references_named(&["crate"]).unwrap();
    let cold_parked = cold.failed_references_named(&["crate"]).unwrap();
    let layer_parked = zone.failed_references_named(&["crate"]).unwrap();
    assert!(!parked_below.is_empty(), "{case}: parked below");
    assert!(!cold_parked.is_empty(), "{case}: cold parked reference");
    let sites = |rows: &[(::shared::UnresolvedReference, ::shared::Node)]| {
        let mut sites: Vec<_> = rows.iter().map(|(reference, node)|
            (node.file_path.clone(), reference.reference_name.clone(), reference.line, reference.column)).collect();
        sites.sort();
        sites
    };
    assert_eq!(sites(&layer_parked), sites(&cold_parked), "{case}: parked references remain visible");
}

macro_rules! cases {
    ($(($name:ident, $replacement:expr, $moved:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            layer_edit_hides_edges_below(stringify!($name), $replacement, $moved);
        })+
    };
}

cases!(
    (moved, "\n\n\npub fn run() { let _value = 1; }\n", true),
    (removed, "pub fn other() {}\n", false),
);
