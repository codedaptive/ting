//! The synthesis gate a sync uses, on a real store (`support::synth_index`): `refresh_synthesis` runs only while
//! `SYNTHESIS_PENDING_KEY` is `"1"` and then sets `"0"`; `synthesis_due` is the key or any pending reference;
//! `file_opens_synthesis` is a synthesized edge touching the file, the file read by the last run, or new content
//! that can feed a pass; a rerun replaces the whole synthesized set; a read error writes nothing and leaves the key.
//! Checked against the functions' contracts (crates/resolve/src/synthesis, fork 4fdda779 src/index.ts:1226-1227,
//! 1240-1242, 1939-1949). Joins the synthesis entry points, the store's synthesis tables and metadata, and
//! `StoreContext`. The project: a Swift protocol whose extension's `draw` Circle overrides, which the interface pass
//! turns into one synthesized edge, Drawable.swift:6 -> Circle.swift:2, resting on Circle's `implements` edge.

use ::resolve_synthesis::{file_opens_synthesis, refresh_synthesis, synthesis_due};
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::shared_model::{EdgeKind, Language, UnresolvedReference};
use graph_data::GraphError;
use ::graph_data::StoreBatch;

use crate::support::synth_index::SynthIndex;

const FILES: [(&str, &str); 4] = [
    ("Drawable.swift", "protocol Drawable {\n    func draw()\n}\n\nextension Drawable {\n    func draw() {}\n}\n"),
    ("Circle.swift", "class Circle: Drawable {\n    func draw() {}\n}\n"),
    // Read by synthesis (it names `class`) but touched by no synthesized edge.
    ("Helper.swift", "class Helper {}\n"),
    // Neither read by synthesis nor touched.
    ("util.swift", "func util() {}\n"),
];

const UPDATED_AT: i64 = 1_700_000_000_000;

fn project() -> SynthIndex {
    SynthIndex::new(&FILES, false)
}

fn flag(p: &SynthIndex) -> Option<String> {
    p.store().metadata(SYNTHESIS_PENDING_KEY).expect("read the key")
}

fn set_flag(p: &SynthIndex, value: &str) {
    p.store().set_metadata(SYNTHESIS_PENDING_KEY, value, UPDATED_AT).expect("set the key");
}

fn synthesized(p: &SynthIndex) -> Vec<(String, String)> {
    p.pairs(&p.synthesized())
}

fn circle_edge() -> Vec<(String, String)> {
    vec![("Drawable.swift:6".to_string(), "Circle.swift:2".to_string())]
}

/// Deletes Circle's `implements Drawable` edge; both its ends stay stored.
fn drop_conformance(p: &SynthIndex) {
    let ids: Vec<i64> = p
        .store()
        .resolution_edges_by_target_name(&["Drawable"], usize::MAX, None)
        .expect("read edges")
        .into_iter()
        .filter(|r| r.edge.kind == EdgeKind::Implements)
        .map(|r| r.edge_id)
        .collect();
    assert_eq!(ids.len(), 1, "Circle's one conformance edge");
    assert_eq!(p.store().delete_edges_by_id(&ids).expect("delete"), 1);
}

#[test]
fn rit_a_read_error_leaves_the_set_and_the_key() {
    let p = project();
    set_flag(&p, "1");
    refresh_synthesis(p.store(), &p.ctx(), UPDATED_AT).expect("refresh");
    drop_conformance(&p);
    set_flag(&p, "1");
    let ctx = p.ctx();
    let _: Vec<String> = ctx.errors.keep(Err(GraphError::ReadOnly));
    let result = refresh_synthesis(p.store(), &ctx, UPDATED_AT);
    assert!(matches!(result, Err(GraphError::ReadOnly)), "{result:?}");
    assert_eq!(synthesized(&p), circle_edge(), "the earlier set stands");
    assert_eq!(flag(&p).as_deref(), Some("1"), "a later call retries");
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_an_open_gate_synthesizes_and_closes", || {
        let p = project();
        set_flag(&p, "1");
        assert_eq!(refresh_synthesis(p.store(), &p.ctx(), UPDATED_AT).expect("refresh"), Some(1));
        assert_eq!(flag(&p).as_deref(), Some("0"));
        assert_eq!(synthesized(&p), circle_edge());
        assert!(p.store().was_synthesis_input("Helper.swift").expect("read"), "the inputs are recorded");
    }),
    ("rit_a_closed_gate_writes_nothing", || {
        let p = project();
        assert_eq!(refresh_synthesis(p.store(), &p.ctx(), UPDATED_AT).expect("refresh"), None, "no key");
        set_flag(&p, "0");
        assert_eq!(refresh_synthesis(p.store(), &p.ctx(), UPDATED_AT).expect("refresh"), None, "key at 0");
        assert_eq!(flag(&p).as_deref(), Some("0"));
        assert!(synthesized(&p).is_empty());
        assert!(!p.store().was_synthesis_input("Helper.swift").expect("read"), "no inputs recorded");
    }),
    ("rit_synthesis_is_due_on_the_key_or_a_pending_reference", || {
        let p = project();
        assert_eq!(p.store().counts().expect("counts").pending_references, 0, "every reference resolved or parked");
        assert!(!synthesis_due(p.store()).expect("due"), "no key, nothing pending");
        set_flag(&p, "1");
        assert!(synthesis_due(p.store()).expect("due"), "key at 1");
        set_flag(&p, "0");
        assert!(!synthesis_due(p.store()).expect("due"), "key at 0, nothing pending");
        let pending = UnresolvedReference {
            from_node_id: "nobody".into(),
            reference_name: "draw".into(),
            reference_kind: EdgeKind::Calls.into(),
            line: 1,
            column: 0,
            file_path: Some("util.swift".into()),
            language: Some(Language::Swift),
            candidates: None,
            row_id: None,
        };
        p.store().write_batch(&StoreBatch { references: &[pending], ..StoreBatch::default() }).expect("write");
        assert!(synthesis_due(p.store()).expect("due"), "key at 0, one reference pending");
    }),
    ("rit_a_file_opens_synthesis_by_its_edges_its_last_read_or_its_new_content", || {
        let p = project();
        let opens = |path: &str, content: Option<&str>| file_opens_synthesis(p.store(), path, content).expect("opens");
        assert!(!opens("Helper.swift", None), "before any run, nothing was read");
        p.synthesize();
        assert!(opens("Circle.swift", None), "a synthesized edge touches it");
        assert!(opens("Drawable.swift", None), "a synthesized edge touches it");
        assert!(opens("Helper.swift", None), "the last run read it");
        assert!(!opens("util.swift", None), "neither touched nor read");
        assert!(!opens("util.swift", Some("func other() {}\n")), "new content no pass reads");
        assert!(opens("util.swift", Some("protocol Shape {}\n")), "new content that names a declaration word");
        assert!(opens("tool.go", Some("package tool\n")), "any Go file");
    }),
    ("rit_a_rerun_replaces_the_synthesized_set", || {
        let p = project();
        set_flag(&p, "1");
        refresh_synthesis(p.store(), &p.ctx(), UPDATED_AT).expect("refresh");
        assert_eq!(synthesized(&p), circle_edge());
        drop_conformance(&p);
        assert_eq!(synthesized(&p), circle_edge(), "the stored set outlives the edge it rested on until a rerun");
        set_flag(&p, "1");
        assert_eq!(refresh_synthesis(p.store(), &p.ctx(), UPDATED_AT).expect("refresh"), Some(0));
        assert!(synthesized(&p).is_empty(), "the rerun's empty set replaced the earlier one");
        assert_eq!(flag(&p).as_deref(), Some("0"));
        let ends = (p.nodes_named("draw", "Drawable.swift").len(), p.nodes_named("draw", "Circle.swift").len());
        assert_eq!(ends, (1, 1), "the old edge's ends are still stored: only the rerun removed it");
    }),
];
