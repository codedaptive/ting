#[path = "answers/fixture.rs"]
mod fixture;
use fixture::{answer, fixture, rows};
use serde_json::json;
use shared_model::EdgeKind;

#[test]
fn imports_are_links_only() {
    let (mut g, mut u) = fixture(&[("a", "b"), ("b", "a")]);
    u.public.insert("b".into());
    g.edges[0].0.kind = EdgeKind::Imports;
    let r = rows(&g, &u);
    assert_eq!(r.as_array().unwrap().len(), 1);
    assert_eq!(r[0]["evidence"]["cycle"], json!(["a", "b"]));
    g.edges[0].0.kind = EdgeKind::Calls;
    u.imports_at.insert("a/f.py".into(), [3].into());
    assert_eq!(rows(&g, &u), json!([]));
}

#[test]
fn owner_vetoes_a_move() {
    let (g, mut u) = fixture(&[("a", "b"), ("x", "b"), ("b", "d"), ("a", "d")]);
    u.forwards.insert("b".into(), 3);
    u.folders.insert("x/f.py".into(), "b".into());
    u.public.insert("b".into());
    let result = rows(&g, &u);
    assert_eq!(result.as_array().unwrap().len(), 1);
    assert_eq!(result[0]["kind"], "around");
    assert_eq!(result[0]["evidence"]["target"], "d");
    let (g, mut u) = fixture(&[("a", "b"), ("b", "b")]);
    u.public.insert("b".into());
    assert_eq!(rows(&g, &u), json!([]));
}

#[test]
fn destination_must_cover_outgoing_edges() {
    let (g, mut u) = fixture(&[("a", "b"), ("b", "d")]);
    u.public.insert("b".into());
    assert_eq!(rows(&g, &u), json!([]));
    u.dependencies.insert("a".into(), ["b".into(), "d".into()].into());
    assert_eq!(rows(&g, &u)[0]["evidence"]["destination"], "a");
    u.identifiers.insert("b".into(), ["crate".into()].into());
    assert_eq!(rows(&g, &u), json!([]));
}

#[test]
fn indirect_dependents_count_once() {
    let (g, mut u) = fixture(&[("app", "a"), ("app", "x"), ("a", "b"), ("x", "b")]);
    u.effects
        .entry("b".into())
        .or_default()
        .insert(("b/f.py".into(), 2, "open".into()));
    assert_eq!(rows(&g, &u)[0]["weight"], 3);
}

#[test]
fn reexport_names_the_binding() {
    let (mut g, mut u) = fixture(&[("a", "b"), ("b", "c"), ("a", "c")]);
    g.edges[1].0.kind = EdgeKind::Imports;
    u.reexports.insert(("b/f.py".into(), 3, "c".into()), "wrapped".into());
    let r = rows(&g, &u);
    assert_eq!(r[0]["evidence"]["wrappers"][0]["item"], "b/f.py::wrapped");
    assert_eq!(r[0]["fix"], "Use b's item b/f.py::wrapped.");
    u.bindings
        .entry("a/f.py".into())
        .or_default()
        .insert("c".into(), ["b".to_string()].into());
    assert_eq!(rows(&g, &u), json!([]));
}

#[test]
fn mismatched_qualifiers_and_unbound_variables() {
    let (mut g, mut u) = fixture(&[("a", "b")]);
    u.public.insert("b".into());
    u.dependencies.insert("a".into(), ["b".into()].into());
    let edge = &mut g.edges[0].0;
    edge.metadata = Some(
        json!({"resolvedBy":"instance-method","refName":"Other::b"})
            .as_object()
            .unwrap()
            .clone(),
    );
    assert_eq!(rows(&g, &u), json!([]));
    g.edges[0].0.kind = EdgeKind::References;
    g.edges[0].0.metadata = Some(
        json!({"resolvedBy":"function-ref","refName":"b"})
            .as_object()
            .unwrap()
            .clone(),
    );
    assert_eq!(rows(&g, &u), json!([]));
}

#[test]
fn signature_needs_an_owner_type() {
    let (mut g, mut u) = fixture(&[("a", "b"), ("c", "b"), ("b", "d"), ("a", "d"), ("c", "d")]);
    u.public.insert("b".into());
    u.forwards.insert("b".into(), 3);
    let mut ty = g.nodes["b"].clone();
    ty.kind = shared_model::NodeKind::Trait;
    ty.name = "Context".into();
    ty.id = "context".into();
    g.nodes.insert(ty.id.clone(), ty);
    let before = rows(&g, &u);
    let mut expected = before.as_array().unwrap().clone();
    assert_eq!(expected.len(), 3);
    expected.retain(|r| r["kind"] != "misplaced");
    assert_eq!(expected.len(), 2);
    u.identifiers.insert("b".into(), ["Context".into()].into());
    assert_eq!(rows(&g, &u), json!(expected));
}

#[test]
fn name_only_is_counted_and_disclosed() {
    let (mut g, mut u) = fixture(&[("a", "b"), ("a", "b")]);
    g.edges[0].1 = true;
    g.edges[0].0.line = Some(2);
    u.public.insert("b".into());
    let result = answer(&g, &u, &[], true);
    assert_eq!(
        result["candidates"][0]["evidence"]["callers"].as_array().unwrap().len(),
        2
    );
    assert_eq!(result["candidates"][0]["weight"], 2);
    assert_eq!(result["completeness"]["reasons"][0]["kind"], "name-only");
    g.edges.reverse();
    assert_eq!(answer(&g, &u, &[], true), result);
}

#[test]
fn public_method_wraps_but_cannot_move_alone() {
    let (mut g, mut u) = fixture(&[("a", "b"), ("b", "c"), ("a", "c")]);
    let method = g.nodes.get_mut("b").unwrap();
    u.forwards.insert("b".into(), 3);
    method.kind = shared_model::NodeKind::Method;
    method.qualified_name = "Api::b".into();
    u.public.insert("b".into());
    let result = rows(&g, &u);
    assert_eq!(result.as_array().unwrap().len(), 1);
    assert_eq!(result[0]["evidence"]["wrappers"][0]["item"], "b/f.py::Api::b");
}
