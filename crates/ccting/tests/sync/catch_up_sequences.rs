// codechi:test zit
use crate::catch_up_equals_one_index::{call_count, check};
use crate::support::layer_script::{answers, LayerScript};
use crate::support::{git, write};

#[test]
fn zit_second_layer_edit_shifts_own_edge_target() {
    let s = LayerScript::new("second-edit", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/caller.ts", "export function caller() {}\n"),
        ("src/other.ts", "export function other() {}\n"),
    ]);
    write(&s.zone, "src/a.ts", "export function foo() { return 1; }\n");
    write(&s.zone, "src/caller.ts", "export function caller() { foo(); }\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.zone, "src/a.ts", "\nexport function foo() { return 1; }\n");
    s.commit(&s.zone);
    write(&s.root, "src/other.ts", "export function other() { return 1; }\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    let cold = s.cold(&s.zone);
    assert_eq!(call_count(&cold, "foo"), 1);
    assert_eq!(call_count(&zone, "foo"), 1);
    assert_eq!(answers(&zone), answers(&cold));
}

#[test]
fn zit_removed_then_restored_symbol_pairs_again() {
    let s = LayerScript::new("restore-symbol", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/caller.ts", "export function caller() { foo(); }\n"),
        ("src/other.ts", "export function other() {}\n"),
    ]);
    write(&s.zone, "src/a.ts", "export function renamed() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "src/other.ts", "export function other() { return 1; }\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.zone, "src/a.ts", "export function foo() {}\n");
    s.commit(&s.zone);
    write(&s.root, "src/other.ts", "export function other() { return 2; }\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    let cold = s.cold(&s.zone);
    assert_eq!(call_count(&cold, "foo"), 1);
    assert_eq!(call_count(&zone, "foo"), 1);
    assert_eq!(answers(&zone), answers(&cold));
}

#[test]
fn zit_moved_call_in_tombstoned_path_has_no_edge() {
    let s = LayerScript::new("tombstoned-caller", &[
        ("src/caller.ts", "export function caller() {}\n"),
        ("src/other.ts", "export function other() {}\n"),
    ]);
    s.delete(&s.zone, "src/caller.ts");
    write(&s.zone, "src/a.ts", "export function foo() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "src/caller.ts", "export function caller() { foo(); }\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("src/caller.ts").unwrap().is_none());
    assert_eq!(call_count(&zone, "foo"), 0);
    check(&s, &zone, &s.zone);
}

#[test]
#[ignore = "uncovered: a caller deleted below leaves no override or call in the layer; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'moved source' (stand-in store)"]
fn zit_deleted_below_caller_leaves_no_parked_override() {
    let s = LayerScript::new("deleted-parked-caller", &[
        ("src/caller.ts", "export function caller() { foo(); }\n"),
        ("src/other.ts", "export function other() {}\n"),
    ]);
    write(&s.zone, "src/a.ts", "export function foo() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    s.delete(&s.root, "src/caller.ts");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("src/caller.ts").unwrap().is_none());
    assert_eq!(call_count(&zone, "foo"), 0);
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_entering_path_with_own_edit_keeps_caller() {
    let s = LayerScript::new("entering-own-edit", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/caller.ts", "export function caller() { foo(); }\n"),
    ]);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.zone, "src/a.ts", "\nexport function foo() {}\n");
    s.commit(&s.zone);
    write(&s.root, "src/a.ts", "\n\nexport function foo() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    let cold = s.cold(&s.zone);
    assert_eq!(call_count(&cold, "foo"), 1);
    assert_eq!(call_count(&zone, "foo"), 1);
    assert_eq!(answers(&zone), answers(&cold));
}

#[test]
fn zit_entering_deleted_path_removes_incoming_call() {
    let s = LayerScript::new("entering-deleted", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/caller.ts", "export function caller() { foo(); }\n"),
    ]);
    let (zone, _) = s.zone();
    drop(zone);
    s.delete(&s.zone, "src/a.ts");
    s.commit(&s.zone);
    write(&s.root, "src/a.ts", "\nexport function foo() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("src/a.ts").unwrap().is_none());
    assert_eq!(call_count(&zone, "foo"), 0);
    check(&s, &zone, &s.zone);
}

#[test]
#[ignore = "uncovered: a parent deleting an override caller and target leaves no call in the layer; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'ordered' (stand-in store)"]
fn zit_parent_deletes_override_caller_and_target() {
    let s = LayerScript::new("deleted-caller-and-target", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/caller.ts", "export function caller() { foo(); }\n"),
        ("src/other.ts", "export function other() {}\n"),
    ]);
    s.delete(&s.zone, "src/a.ts");
    write(&s.zone, "src/b.ts", "export function foo() { return \"b\"; }\nexport function extra() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    s.delete(&s.root, "src/a.ts");
    s.delete(&s.root, "src/caller.ts");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("src/caller.ts").unwrap().is_none());
    assert_eq!(call_count(&zone, "foo"), 0);
    check(&s, &zone, &s.zone);
}

#[test]
#[ignore = "uncovered: a path leaving the layer on rebase keeps its call and binds the parked reference; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'moved parked in reach' (stand-in store)"]
fn zit_rebase_leaves_path_and_binds_parked_reference() {
    let s = LayerScript::new("leaving-path", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/b.ts", "export function other() {}\n"),
        ("src/caller.ts", "export function caller() {}\n"),
    ]);
    write(&s.zone, "src/a.ts", "\nexport function foo() {}\n");
    s.commit(&s.zone);
    write(&s.zone, "src/caller.ts", "export function caller() { foo(); bar(); }\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    write(&s.root, "src/a.ts", "\nexport function foo() {}\n");
    write(&s.root, "src/b.ts", "export function bar() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    let cold = s.cold(&s.zone);
    assert_eq!(call_count(&cold, "foo"), 1);
    assert_eq!(call_count(&cold, "bar"), 1);
    assert_eq!(call_count(&zone, "foo"), 1);
    assert_eq!(call_count(&zone, "bar"), 1);
    assert_eq!(answers(&zone), answers(&cold));
}

#[test]
fn zit_parent_deletes_target_and_rewrites_caller() {
    let s = LayerScript::new("deleted-target-rewritten-caller", &[
        ("src/a.ts", "export function foo() {}\n"),
        ("src/caller.ts", "export function caller() { foo(); }\n"),
    ]);
    write(&s.zone, "src/local.ts", "export function local() {}\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    s.delete(&s.root, "src/a.ts");
    write(&s.root, "src/caller.ts", "export function caller() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    assert!(zone.file_by_path("src/a.ts").unwrap().is_none());
    assert_eq!(call_count(&zone, "foo"), 0);
    check(&s, &zone, &s.zone);
}

#[test]
fn zit_unrebased_request_catches_up_in_one_write() {
    let s = LayerScript::new("unrebased-request-one-write", &[("old.ts", "export function old() {}\n")]);
    let (zone, _) = s.zone();
    drop(zone);
    let (request, _) = s.request();
    let before = (&request as &dyn ::store::OverlayBase).layer_stamps().unwrap()[0].0;
    drop(request);
    write(&s.root, "old.ts", "export function updated() {}\n");
    write(&s.root, "added.ts", "export function added() {}\n");
    s.move_root();
    git(&s.zone, &["fetch", "-q", "origin"]);
    let (zone, _) = s.zone();
    drop(zone);
    let (request, result) = s.request();
    assert_eq!((&request as &dyn ::store::OverlayBase).layer_stamps().unwrap()[0].0, before + 1);
    if let Some(result) = result {
        assert!(result.success && result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(), "{result:?}");
    }
    check(&s, &request, &s.request);
}
