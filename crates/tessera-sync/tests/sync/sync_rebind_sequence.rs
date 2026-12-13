//! Sync rebind, continued (`sync_rebind.rs` has the single-step cases): the per-name ceiling on a hub name, a
//! definition added across a sequence of syncs, and a removed duplicate re-opening a parked reference. Fork
//! 4fdda779, `__tests__/sync-rebuild-convergence.test.ts` and extraction/index.ts.

use crate::sync_rebind_support::indexed;

pub(crate) fn cases(cases: &mut crate::Cases) {
    // Hub file (convergence:414): 501 callers of `push` exceed the 500-per-name ceiling, so the sync declines to rebind
    // `push` and every edge stays on its old target; `tug`, under the ceiling in the same sync, rebinds. Knowingly not
    // a cold build's answer for `push`.
    cases.check("rit_a_name_over_the_ceiling_is_declined_while_a_rare_name_rebinds", move || {
        const OVER_CEILING: usize = 501;
        let hot: String =
            (0..OVER_CEILING).map(|i| format!("export function hot{i}(): number {{\n  return push({i});\n}}\n")).collect();
        let defs = "export function push(n: number): number {\n  return n;\n}\nexport function tug(n: number): number {\n  return n;\n}\n";
        let fixture = indexed("rebind-hub", &[
            ("src/hot.ts", &hot),
            ("src/rare.ts", "export function rare(): number {\n  return tug(1);\n}\n"),
            ("src/zzz_defs.ts", defs),
        ]);
        assert_eq!(fixture.call_targets("push"), vec!["src/zzz_defs.ts"; OVER_CEILING]);
        assert_eq!(fixture.call_targets("tug"), ["src/zzz_defs.ts"]);
        fixture.write("src/aaa.ts", &defs.replace("return n;", "return n * 2;"));
        fixture.sync();
        assert_eq!(fixture.call_targets("push"), vec!["src/zzz_defs.ts"; OVER_CEILING], "push is declined, not rebound");
        assert_eq!(fixture.call_targets("tug"), ["src/aaa.ts"], "the control rebinds");
    });

    // Added definition changing a lower binding (convergence:144 within the full :297 sequence): adds, a body-only
    // edit, a move, a definition for a reference that never resolved, a delete of the winner, and a new winner last,
    // so the final state is one only re-resolution reaches.
    cases.check("rit_a_sequence_of_adds_edits_moves_and_deletes_stays_converged", move || {
        let defn = |name: &str, body: &str| format!("export function {name}(n: number): number {{\n  return {body};\n}}\n");
        let caller = "export function run(): number {\n  return pct(1) + fmt(2) + collect(3);\n}\n";
        let fixture = indexed("rebind-sequence", &[
            ("src/caller.ts", caller),
            ("src/util/zeta.ts", &defn("pct", "n")),
            ("src/util/omega.ts", &defn("fmt", "n")),
        ]);
        fixture.write("src/util/alpha.ts", &defn("pct", "n * 2"));
        fixture.sync();
        assert_eq!(fixture.call_targets("pct"), ["src/util/alpha.ts"], "step 1: the added first definition wins");
        fixture.write("src/util/alpha.ts", &defn("pct", "n * 3"));
        fixture.sync();
        fixture.write("src/util/omega.ts", &defn("other", "n"));
        fixture.write("src/util/beta.ts", &defn("fmt", "n"));
        fixture.sync();
        fixture.write("src/util/gamma.ts", &defn("collect", "n"));
        fixture.sync();
        fixture.remove("src/util/alpha.ts");
        fixture.sync();
        fixture.write("src/util/aaa.ts", &defn("pct", "n * 5"));
        fixture.sync();
        assert_eq!(fixture.call_targets("pct"), ["src/util/aaa.ts"]);
        assert_eq!(fixture.call_targets("fmt"), ["src/util/beta.ts"]);
        assert_eq!(fixture.call_targets("collect"), ["src/util/gamma.ts"]);
        fixture.assert_converged();
    });

    // Removed duplicate re-opening a parked reference (fork 4fdda779: after the rebind, src/index.ts:1641-1650 reopens the
    // failed refs under the changed names, reopenFailedReferences(getRetryableFailedReferences(definitionDelta)), at
    // src/db/queries.ts:5294 and 5011; the fork has no test). Tessera parks a call whose name has more than 500
    // definitions (`AMBIGUOUS_NAME_CEILING`, in resolve/src/name_match/ambiguous_name_ceiling.rs). With 501 `pct`s the
    // unchanged caller is parked; deleting alpha.ts leaves 500, which a cold build binds into zzz_defs.ts, so only a
    // reopen of the parked call reaches it.
    cases.check("rit_a_removed_duplicate_reopens_a_parked_call", move || {
        const AT_CEILING: usize = 500;
        let pct = "export function pct(n: number): number {\n  return n;\n}\n";
        let fixture = indexed("rebind-parked", &[
            ("src/caller.ts", "export function run(): number {\n  return pct(1);\n}\n"),
            ("src/alpha.ts", pct),
            ("src/zzz_defs.ts", &pct.repeat(AT_CEILING)),
        ]);
        assert!(fixture.call_targets("pct").is_empty(), "501 candidates: the call is parked, not bound");
        fixture.remove("src/alpha.ts");
        fixture.sync();
        assert_eq!(fixture.call_targets("pct"), ["src/zzz_defs.ts"], "500 candidates: the reopened call binds");
        fixture.assert_converged();
    });

    // Pass 1 over the changed files only (fork 4fdda779 resolves the changed files' references before the
    // watermark, src/index.ts:1378-1396 and 1421, and sweeps the rest after the rebind, :1733-1777). hot.ts holds 497
    // unimported `push` calls; pinned.ts imports and calls zzz_mod.ts's `push`. The sync turns zzz_mod.ts's `push` into a
    // constant, which cannot pair with the old function (pair_reindexed_nodes, kind and name), so pinned.ts's import
    // and call go back to pending; and it adds aaa.ts, a new first `push`. The ceiling counts every non-heuristic edge
    // into a `push` node, the three `contains` edges included: at the watermark that is 497 + 3 = 500 when pinned.ts's two
    // references wait for the sweep, so the rebind reopens hot.ts's calls and they bind to aaa.ts, as a cold build
    // does; resolving pinned.ts (unchanged) in pass 1 makes it 502, over the ceiling, and hot.ts stays on ppp.ts.
    // 498 calls tip even the correct sync over the ceiling: 497 is the exact boundary.
    cases.check("rit_an_unchanged_files_pending_references_do_not_count_against_the_ceiling", move || {
        const CALLS: usize = 497;
        let hot: String =
            (0..CALLS).map(|i| format!("export function hot{i}(): number {{\n  return push({i});\n}}\n")).collect();
        let push = "export function push(n: number): number {\n  return n;\n}\n";
        let pinned = "import { push } from './zzz_mod';\nexport function p(): number {\n  return push(0);\n}\n";
        let fixture = indexed("rebind-pass1-ceiling", &[
            ("src/ppp.ts", push),
            ("src/zzz_mod.ts", push),
            ("src/hot.ts", &hot),
            ("src/pinned.ts", pinned),
        ]);
        let tally = |files: Vec<String>| {
            let mut counts = std::collections::BTreeMap::new();
            files.into_iter().for_each(|file| *counts.entry(file).or_insert(0usize) += 1);
            counts.into_iter().collect::<Vec<_>>()
        };
        let built = vec![("src/ppp.ts".to_string(), CALLS), ("src/zzz_mod.ts".to_string(), 1)];
        assert_eq!(tally(fixture.call_targets("push")), built, "the unimported calls bind to ppp.ts; pinned.ts's import binds one more");
        // 497 + pinned.ts's call and import + two `contains`.
        assert_eq!(fixture.store.resolution_edges_by_target_name(&["push"], usize::MAX, None).unwrap().len(), 501);
        fixture.write("src/zzz_mod.ts", "export const push = 5;\n");
        fixture.write("src/aaa.ts", "export function push(n: number): number {\n  return n * 2;\n}\n");
        let rebound = vec![("src/aaa.ts".to_string(), CALLS), ("src/zzz_mod.ts".to_string(), 1)];
        assert_eq!(tally(fixture.rebuilt_call_targets("cold", "push")), rebound, "a cold build of the final tree");
        fixture.sync();
        assert_eq!(tally(fixture.call_targets("push")), rebound, "hot.ts rebinds to aaa.ts; pinned.ts binds through its import again");
        // 497 + pinned.ts's call and import, bound again by the sweep + three `contains`.
        assert_eq!(fixture.store.resolution_edges_by_target_name(&["push"], usize::MAX, None).unwrap().len(), 502);
        fixture.assert_converged();
    });
}
