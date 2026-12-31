// codechi:test zut
//! Sync rebind: an incremental sync must reach the edges a cold build of the same tree reaches, though resolution
//! binds a name project-wide and the sync re-reads only the files that changed. The cases are the fork's convergence
//! suite (fork 4fdda779, `__tests__/sync-rebuild-convergence.test.ts`). Each caller file is left unchanged by the
//! sync, so only a rebind can move its edge.

use crate::sync_rebind_support::indexed;

const CALLER: (&str, &str) = ("src/caller.ts", "export function run(): number {\n  return pct(1);\n}\n");

fn pct(times: u32) -> String {
    format!("export function pct(n: number): number {{\n  return n * {times};\n}}\n")
}

// Line shift only (convergence:297 step 2, and a definition moved down a line): the name set is unchanged, the
// callee's node id moves with its line, and the unchanged caller's edge must follow it.
#[test]
fn rit_a_line_shift_in_the_callee_keeps_the_callers_edge() {
    let fixture = indexed("rebind-shift", &[CALLER, ("src/zeta.ts", &pct(1))]);
    fixture.write("src/zeta.ts", &format!("// moved down\n\n{}", pct(3)));
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/zeta.ts"]);
    fixture.assert_converged();
}

// Move A to B (convergence:297 step 3): `fmt` leaves omega.ts for beta.ts.
#[test]
fn rit_a_definition_moved_to_another_file_rebinds_its_caller() {
    let caller = ("src/caller.ts", "export function run(): number {\n  return fmt(2);\n}\n");
    let fmt = "export function fmt(n: number): number {\n  return n;\n}\n";
    let fixture = indexed("rebind-move", &[caller, ("src/util/omega.ts", fmt)]);
    fixture.write("src/util/omega.ts", "export function other(n: number): number {\n  return n;\n}\n");
    fixture.write("src/util/beta.ts", fmt);
    fixture.sync();
    assert_eq!(fixture.call_targets("fmt"), ["src/util/beta.ts"]);
    fixture.assert_converged();
}

// Rename (convergence:297; the per-file name delta, fork extraction/index.ts:4091-4109): `fmt` becomes `format` in
// place. The `fmt` caller loses its edge; a `format` caller that never resolved gains one.
#[test]
fn rit_a_renamed_definition_drops_the_old_name_and_binds_the_new() {
    let old = ("src/caller.ts", "export function run(): number {\n  return fmt(2);\n}\n");
    let new = ("src/later.ts", "export function later(): number {\n  return format(3);\n}\n");
    let fixture = indexed("rebind-rename", &[old, new, ("src/util/omega.ts", "export function fmt(n: number): number {\n  return n;\n}\n")]);
    fixture.write("src/util/omega.ts", "export function format(n: number): number {\n  return n + 0;\n}\n");
    fixture.sync();
    assert!(fixture.call_targets("fmt").is_empty());
    assert_eq!(fixture.call_targets("format"), ["src/util/omega.ts"]);
    fixture.assert_converged();
}

// Delete (convergence:251): removing the first of two `pct`s rebinds the unchanged caller to the other.
#[test]
fn rit_a_deleted_winner_rebinds_its_caller_to_the_remaining_definition() {
    let fixture = indexed("rebind-delete", &[CALLER, ("src/alpha.ts", &pct(1)), ("src/zeta.ts", &pct(2))]);
    fixture.remove("src/alpha.ts");
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/zeta.ts"]);
    fixture.assert_converged();
}

// Added duplicate name (convergence:144): alpha.ts sorts before zeta.ts, so it is the cold build's answer.
#[test]
fn rit_an_added_duplicate_that_sorts_first_rebinds_the_unchanged_caller() {
    let fixture = indexed("rebind-add-first", &[CALLER, ("src/zeta.ts", &pct(1))]);
    fixture.write("src/alpha.ts", &pct(2));
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/alpha.ts"]);
    fixture.assert_converged();
}

// Added duplicate name (convergence:160): zeta.ts sorts last, so the caller keeps exactly one edge, to alpha.ts.
#[test]
fn rit_an_added_duplicate_that_sorts_last_keeps_one_edge_to_the_first() {
    let fixture = indexed("rebind-add-last", &[CALLER, ("src/alpha.ts", &pct(1))]);
    fixture.write("src/zeta.ts", &pct(2));
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/alpha.ts"]);
    fixture.assert_converged();
}

// Added duplicate name (convergence:274): the name is added in one changed file while another changed file already
// defined it, so a batch-wide name set would cancel it out; the delta is per file.
#[test]
fn rit_a_name_added_beside_an_edited_file_that_already_had_it_is_still_rebound() {
    let keep = "export function keep(): number {\n  return 0;\n}\n";
    let fixture = indexed("rebind-per-file", &[CALLER, ("src/zeta.ts", &format!("{}{keep}", pct(1)))]);
    fixture.write("src/alpha.ts", &pct(2));
    fixture.write("src/zeta.ts", &format!("{}{keep}", pct(3)));
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/alpha.ts"]);
    fixture.assert_converged();
}
