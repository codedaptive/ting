// codechi:test zit
use crate::support::layer_script::{answers, LayerScript};
use crate::support::{git, write};

pub(super) fn check(script: &LayerScript, layer: &::store::Store, folder: &std::path::Path) {
    let cold = script.cold(folder);
    assert_eq!(answers(layer), answers(&cold));
}

fn commit_is_readable(folder: &std::path::Path, commit: &str) -> bool {
    std::process::Command::new("git").args(["cat-file", "-e", commit]).current_dir(folder)
        .status().unwrap().success()
}

pub(super) fn call_count(store: &::store::Store, name: &str) -> usize {
    let nodes = store.nodes_by_name(name).unwrap();
    let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
    store.edges_into(&ids, &[::shared::EdgeKind::Calls]).unwrap().len()
}

#[test]
fn zit_pruned_recorded_parent_rebuilds_layer() {
    let s = LayerScript::new("pruned-parent", &[("old.ts", "export function old() {}\n")]);
    let recorded = git(&s.root, &["rev-parse", "HEAD"]);
    write(&s.zone, "local.ts", "export function local() {}\n");
    let (zone, _) = s.zone();
    drop(zone);
    let old_base = s.tree.root.join("old-base.db");
    rusqlite::Connection::open(s.base.path()).unwrap()
        .execute("VACUUM INTO ?1", [old_base.to_str().unwrap()]).unwrap();
    let old = ::store::LayeredStore::open_reader(
        &s.zone_db(), Box::new(::store::Store::open_reader(&old_base).unwrap()),
    ).unwrap().into_store();
    assert_eq!(old.nodes_by_name("local").unwrap().len(), 1);
    write(&s.zone, "local.ts", "export function replacement() {}\n");
    write(&s.root, "old.ts", "export function updated() {}\n");
    s.rewrite_root();
    s.prune_parent_commit();
    assert!(!commit_is_readable(&s.zone, &recorded));
    let (zone, result) = s.zone();
    let result = result.unwrap();
    assert!(result.success && result.added.iter().any(|path| path == "local.ts"), "{result:?}");
    assert_eq!(old.nodes_by_name("local").unwrap().len(), 1);
    assert!(old.nodes_by_name("replacement").unwrap().is_empty());
    assert_eq!(zone.nodes_by_name("replacement").unwrap().len(), 1);
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_shallow_parent_without_recorded_commit_rebuilds_layer() {
    let s = LayerScript::new("shallow-parent", &[("old.ts", "export function old() {}\n")]);
    let recorded = git(&s.root, &["rev-parse", "HEAD"]);
    write(&s.zone, "local.ts", "export function local() {}\n");
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "old.ts", "export function updated() {}\n");
    s.move_root();
    let shallow = s.shallow_root();
    write(&shallow, "local.ts", "export function local() {}\n");
    assert!(!commit_is_readable(&shallow, &recorded));
    let (zone, result) = s.zone_at(&shallow);
    let result = result.unwrap();
    assert!(result.success && result.added.iter().any(|path| path == "local.ts"), "{result:?}");
    check(&s, &zone, &shallow);
}

#[test]
fn zit_entering_paths_resolve_after_all_batches() {
    let s = LayerScript::new("entering-batch-order", &[
        ("src/a.ts", "export function caller() { added(); }\n"),
        ("src/b.ts", "export function added() {}\n"),
    ]);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "src/a.ts", "export function caller() {}\n");
    write(&s.root, "src/b.ts", "export function other() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, result) = s.zone();
    let result = result.unwrap();
    assert!(result.success, "{result:?}");
    let touched: std::collections::HashSet<_> = result.added.iter().chain(&result.modified).map(String::as_str).collect();
    assert!(touched.contains("src/a.ts") && touched.contains("src/b.ts"), "{result:?}");
    let cold = s.cold(&s.zone);
    assert_eq!(call_count(&cold, "added"), 1);
    assert_eq!(call_count(&zone, "added"), 1);
    assert_eq!(answers(&zone), answers(&cold));
}

#[test]
fn zit_rebased_folder_inherits_moved_parent() {
    let s = LayerScript::new("rebased-parent", &[("a.ts", "export function old() {}\n")]);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "a.ts", "export function updated() {}\n");
    s.move_root();
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_zone_moves_under_unrebased_request() {
    let s = LayerScript::new("zone-moves-child-stays", &[("a.ts", "export function old() {}\n")]);
    let (zone, _) = s.zone();
    drop(zone);
    let (request, _) = s.request();
    drop(request);
    write(&s.zone, "a.ts", "export function updated() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    git(&s.request, &["fetch", "-q", "origin"]);
    let (request, _) = s.request();
    check(&s, &request, &s.request);
}

#[test]
fn zit_rebase_returns_held_path_to_parent() {
    let s = LayerScript::new("return-on-rebase", &[("a.ts", "export function before() {}\n")]);
    write(&s.zone, "a.ts", "export function after() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "a.ts", "export function after() {}\n");
    s.move_root();
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_scope_file_moved_below_rebuilds_layer() {
    let s = LayerScript::new("scope-move", &[
        (".gitignore", "# initial scope\n"),
        ("keep.rs", "pub fn keep() {}\n"),
        ("excluded.rs", "pub fn excluded() {}\n"),
    ]);
    write(&s.zone, "local.rs", "pub fn local() {}\n");
    let (layer, _) = s.zone();
    drop(layer);
    write(&s.root, ".gitignore", "excluded.rs\n");
    s.move_root();
    s.rebase(&s.zone);
    let (layer, result) = s.zone();
    let result = result.unwrap();
    assert!(result.success && result.added.iter().any(|path| path == "local.rs"), "{result:?}");
    assert!(layer.file_by_path("excluded.rs").unwrap().is_none());
    check(&s, &layer, &s.zone);
}

#[test]
#[ignore = "uncovered: a parent-only .git/info/exclude edit rebuilds the own layer; temporarily ignored: LayerScript catch_up_overlay records no LayerBelow scope digest and no builder fixture asserts it; common path only: sync zit_a_catch_up_sees_an_info_exclude_edit_made_while_nothing_watched (plain index, no layer)"]
fn zit_parent_exclude_only_rebuilds_layer() {
    let s = LayerScript::new("parent-exclude", &[
        ("target.ts", "export function target() {}\n"),
    ]);
    write(&s.zone, "caller.ts", "export function caller() { target(); }\n");
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, ".git/info/exclude", "target.ts\n");
    let result = ::index::overlay::sync_base(&s.root, &s.base, &mut None, &s.vcs,
        &LayerScript::options(&s.vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let (zone, result) = s.zone();
    let result = result.unwrap();
    assert!(result.success && result.added.iter().any(|path| path == "caller.ts"), "{result:?}");
    let cold = s.cold(&s.zone);
    assert_eq!(call_count(&cold, "target"), 1);
    assert_eq!(call_count(&zone, "target"), 1);
    assert_eq!(answers(&zone), answers(&cold));
}

#[test]
#[ignore = "uncovered: a ref layer behind its moved parent keeps its own commit; temporarily ignored: catch_up_overlay reads a folder, has no ref-layer commit source, and no builder fixture asserts it; common path only: sync zit_unrebased_zone_and_request_keep_old_tree_after_root_moves (folder layers, not a ref layer)"]
fn zit_ref_layer_behind_parent_keeps_its_commit() {
    let s = LayerScript::new("behind-ref", &[("a.ts", "export function old() {}\n")]);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "a.ts", "export function updated() {}\n");
    write(&s.root, "added.ts", "export function added() {}\n");
    s.move_root();
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("added.ts").unwrap().is_none());
    assert_eq!(zone.nodes_by_name("old").unwrap().len(), 1);
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_unrebased_zone_and_request_keep_old_tree_after_root_moves() {
    let s = LayerScript::new("unrebased-stack", &[("old.rs", "pub fn old_fn() {}\n")]);
    let (zone, _) = s.zone();
    drop(zone);
    let (request, _) = s.request();
    drop(request);
    write(&s.root, "old.rs", "pub fn new_fn() {}\n");
    write(&s.root, "added.rs", "pub fn added() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("added.rs").unwrap().is_none());
    check(&s, &zone, &s.zone);
    drop(zone);
    let (request, _) = s.request();
    assert!(request.file_by_path("added.rs").unwrap().is_none());
    check(&s, &request, &s.request);
}

#[test]
fn zit_unreached_move_keeps_layer_content_and_syncs_no_paths() {
    let s = LayerScript::new("unreached-content", &[("unrelated.rs", "pub fn old() {}\n")]);
    let (zone, _) = s.zone();
    let before = (&zone as &dyn ::store::OverlayBase).content_chain().unwrap()[0];
    drop(zone);
    write(&s.root, "unrelated.rs", "pub fn new_name() {}\n");
    s.move_root();
    s.rebase(&s.zone);
    let (zone, result) = s.zone();
    assert_eq!((&zone as &dyn ::store::OverlayBase).content_chain().unwrap()[0], before);
    if let Some(result) = result {
        assert!(result.success && result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(), "{result:?}");
    }
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_unreached_move_writes_once() {
    let s = LayerScript::new("unreached-write", &[("unrelated.rs", "pub fn old() {}\n")]);
    let (zone, _) = s.zone();
    let before = (&zone as &dyn ::store::OverlayBase).layer_stamps().unwrap()[0].0;
    drop(zone);
    write(&s.root, "unrelated.rs", "pub fn new_name() {}\n");
    s.move_root();
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    assert_eq!((&zone as &dyn ::store::OverlayBase).layer_stamps().unwrap()[0].0, before + 1);
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_fetch_without_rebase_keeps_folder_tree() {
    let s = LayerScript::new("fetch-no-rebase", &[("old.rs", "pub fn old_fn() {}\n")]);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "old.rs", "pub fn new_fn() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    check(&s, &zone, &s.zone);
}
