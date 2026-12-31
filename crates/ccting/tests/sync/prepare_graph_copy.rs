// codechi:test zit
use std::sync::atomic::{AtomicBool, Ordering};

use ::index::overlay::catch_up_overlay;
use ::index::{IndexOptions, IndexPhase, IndexProgress, NoSearchSink};
use ::store::{IndexCompletion, LayeredStore, Store};

use crate::support::layer_script::LayerScript;
use crate::support::{git, temp_tree, write};

macro_rules! copy_case {
    ($name:ident, $cancel:expr) => {
        #[test]
        fn $name() {
            let s = LayerScript::new(stringify!($name), &[("base.rs", "pub fn base_old() {}\n")]);
            write(&s.zone, "own.rs", "pub fn own_old() {}\n");
            s.commit(&s.zone);
            let (layer, _) = s.zone();
            drop(layer);
            let old_base = s.tree.root.join("old-base.db");
            let db = rusqlite::Connection::open(s.base.path()).unwrap();
            db.execute("VACUUM INTO ?1", [old_base.to_str().unwrap()]).unwrap();
            drop(db);
            let path = s.zone_db();
            let old = LayeredStore::open_reader(&path, Box::new(Store::open_reader(&old_base).unwrap()))
                .unwrap().into_store();
            assert_eq!(old.nodes_by_name("own_old").unwrap().len(), 1);
            write(&s.root, "base.rs", "pub fn base_new() {}\n");
            s.move_root();
            s.rebase(&s.zone);
            write(&s.zone, "own.rs", "pub fn own_new() {}\n");
            let cancelled = AtomicBool::new(false);
            let mut progress = |p: &IndexProgress| {
                if $cancel && matches!(p.phase, IndexPhase::Storing) {
                    cancelled.store(true, Ordering::SeqCst);
                }
            };
            let result = catch_up_overlay(&path, &|| Ok(Box::new(Store::open_reader(s.base.path()).unwrap())),
                &s.vcs, &s.zone, &LayerScript::options(&s.vcs), &mut progress, Some(&cancelled));
            assert!(result.is_ok(), "catch-up over a move below must complete or report cancellation");
            let (new, result) = result.unwrap();
            assert!(!path.with_file_name("rebuild").exists());
            if $cancel {
                assert!(cancelled.load(Ordering::SeqCst));
                assert!(result.is_some_and(|result| result.cancelled));
                drop(new);
                let live = LayeredStore::open_reader(&path, Box::new(Store::open_reader(&old_base).unwrap()))
                    .unwrap().into_store();
                let old_rows = live.nodes_by_name("own_old");
                assert!(old_rows.is_ok(), "cancelled catch-up changed the live layer's pin");
                assert_eq!(old_rows.unwrap().len(), 1);
                assert!(live.nodes_by_name("own_new").unwrap().is_empty());
            } else {
                assert!(result.is_some_and(|result| result.success));
                let old_rows = old.nodes_by_name("own_old");
                assert!(old_rows.is_ok(), "the pre-switch reader must retain its old pin");
                assert_eq!(old_rows.unwrap().len(), 1);
                assert!(old.nodes_by_name("own_new").unwrap().is_empty());
                assert_eq!(new.nodes_by_name("own_new").unwrap().len(), 1);
                assert!(new.nodes_by_name("own_old").unwrap().is_empty());
                let live = LayeredStore::open_reader(&path, Box::new(Store::open_reader(s.base.path()).unwrap()))
                    .unwrap().into_store();
                assert_eq!(live.nodes_by_name("own_new").unwrap().len(), 1);
                assert!(live.nodes_by_name("own_old").unwrap().is_empty());
            }
        }
    };
}

copy_case!(zit_reader_keeps_old_layer_after_copy_switch, false);
copy_case!(zit_cancelled_copy_keeps_live_layer, true);

#[test]
fn zit_pending_below_is_not_resolved_by_layer_catch_up() {
    let tree = temp_tree("pending-below-layer");
    let root = tree.root.join("root");
    write(&root, "caller.rs", "pub fn caller() { target(); }\n");
    write(&root, "target.rs", "pub fn target() {}\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let vcs = ::repo_state::GitVcs::default();
    let base_path = tree.root.join("base.db");
    let base = Store::open_writer(&base_path).unwrap();
    let base_options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, ..Default::default() };
    assert!(::index::index_repo(&root, &base, &base_options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let pending = base.counts().unwrap().pending_references;
    assert!(pending > 0);
    let zone = tree.root.join("zone");
    git(&tree.root, &["clone", "-q", root.to_str().unwrap(), zone.to_str().unwrap()]);
    write(&zone, "target.rs", "pub fn target() { let _changed = 1; }\n");
    base.begin_index_job(2_000).unwrap();
    let path = tree.root.join("zone.db");
    let options = IndexOptions { git: Some(&vcs), resolve: true, threads: 1, ..Default::default() };
    let result = catch_up_overlay(&path, &|| Ok(Box::new(Store::open_reader(&base_path).unwrap())),
        &vcs, &zone, &options, &mut |_| {}, None);
    assert!(result.is_ok(), "the layer must not wait for the base job");
    let (layer, result) = result.unwrap();
    assert!(result.as_ref().is_some_and(|result| result.success), "{result:?}");
    assert_eq!(layer.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(base.counts().unwrap().pending_references, pending);
    let callers = layer.nodes_by_name("caller").unwrap();
    assert_eq!(callers.len(), 1);
    assert!(layer.edges_out_of(&[&callers[0].id], &[::shared::EdgeKind::Calls]).unwrap().is_empty());
    drop(layer);
    assert!(::index::sync_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(base.counts().unwrap().pending_references, 0);
    let (layer, _) = catch_up_overlay(&path, &|| Ok(Box::new(Store::open_reader(&base_path).unwrap())),
        &vcs, &zone, &options, &mut |_| {}, None).unwrap();
    assert_eq!(layer.completion().unwrap(), IndexCompletion::Complete);
}
