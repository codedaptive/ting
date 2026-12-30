// codechi:test zut
use crate::done::lineage::storage::render_storage_report;
use crate::done::lineage::storage::StorageKind::{Generation, Graph, Other, Search};
use crate::lineage_storage_fixtures::{file, run, step};

#[test]
fn zut_render_storage_report() {
    let plain = run("p", &[("layout", "plain"), ("shape_levels", "3")]);
    let sparse = run("s", &[("layout", "sparse"), ("shape_levels", "3")]);
    let mut steps = [
        step("01-first-checkout", vec![file("state", "graphs/a.db", Some(10), Graph)], None),
        step("02-checkout-2", vec![file("state", "graphs/a.db", Some(16), Graph)], Some(25)),
        step("03-checkout-3", vec![
            file("state", "graphs/a.db", Some(10), Graph),
            file("clone/.ccting", "ccting-own-2.db", Some(2), Generation),
            file("state", "graphs/a.search.db", Some(3), Search),
            file("clone/.ccting", "log", Some(9), Other),
            file("state", "graphs/b.db", None, Graph),
        ], Some(36)),
        step("04-compare-level-1", vec![file("state", "graphs/a.db", Some(26), Graph)], None),
        step("05-compare-level-2", vec![file("state", "graphs/a.db", Some(28), Graph)], None),
        step("06-expected-view", vec![file("state", "graphs/a.db", Some(30), Graph)], None),
        step("07-edit", vec![file("clone/.ccting", "log", Some(21), Other)], None),
        step("08-pre-removed", vec![file("state", "graphs/a.db", Some(25), Graph)], None),
        step("09-removed", vec![file("state", "graphs/a.db", Some(9), Graph)], None),
    ];
    steps[1].pins = vec![("old".into(), vec!["clone".into()])];
    steps[2].pins = vec![("a".into(), vec!["clone".into(), "levels/1-zone".into()])];
    steps[4].unread = vec!["clone".into(), "levels/1-zone".into()];
    steps[7].pins = vec![("before".into(), vec!["clone".into()])];
    steps[8].pins = vec![("after".into(), vec!["clone".into()])];
    let partial = [
        steps[0].clone(),
        step("02-checkout-3", vec![file("state", "graphs/a.db", Some(17), Graph)], None),
        steps[6].clone(),
        steps[8].clone(),
    ];
    let runs = [(&plain, &steps[..]), (&sparse, &partial[..])];
    let empty = [(&sparse, &[][..])];
    let nine = run("p9", &[("layout", "plain"), ("shape_levels", "9")]);
    let nine_runs = [(&nine, &[][..])];
    let given = run("g", &[("layout", "given"), ("shape_levels", "4")]);
    let measured = [
        steps[0].clone(),
        step("08-compare-level-4", vec![file("state", "graphs/a.db", Some(40), Graph)], None),
        step("09-expected-view", vec![file("state", "graphs/a.db", Some(41), Graph)], None),
    ];
    let given_runs = [(&given, &measured[..])];
    assert_eq!(render_storage_report("other", &runs), "");
    for (layout, input, present, absent, listings) in [
        ("plain", &runs[..], vec![
            "\n## Storage: p\n\n",
            "| step | graph | generation | search | other | total | change | peak |",
            "| 01-first-checkout | 10 | 0 | 0 | 0 | 10 | +10 | unknown |",
            "| 02-checkout-2 | 16 | 0 | 0 | 0 | 16 | +6 | 25 |",
            "| 03-checkout-3 | 10 | 2 | 3 | 9 | 24 | +8 | 36 |",
            "| 04-compare-level-1 | 26 | 0 | 0 | 0 | 26 | +2 | unknown |",
            "| 05-compare-level-2 | 28 | 0 | 0 | 0 | 28 | +2 | unknown |",
            "| 06-expected-view | 30 | 0 | 0 | 0 | 30 | +2 | unknown |",
            "| 07-edit | 0 | 0 | 0 | 21 | 21 | -9 | unknown |",
            "| 08-pre-removed | 25 | 0 | 0 | 0 | 25 | - | unknown |",
            "| 09-removed | 9 | 0 | 0 | 0 | 9 | -16 | unknown |",
            "first checkout: 10 B",
            "(checkout-2): 6 B",
            "(checkout-3): 8 B",
            "one small edit: -9 B",
            "freed at once after one folder is removed: 16 B",
            "freed after leases and retention: unknown (not observed)",
            "| graph | pinned by |",
            "| a | clone, levels/1-zone |",
            "### 05-compare-level-2\n\n- status unknown for clone\n- status unknown for levels/1-zone",
            "| file | kind | bytes |",
            "| state/graphs/a.db | graph | 10 |",
            "| state/graphs/b.db | graph | absent |",
            "| clone/.ccting/ccting-own-2.db | generation | 2 |",
            "| state/graphs/a.search.db | search | 3 |",
            "| clone/.ccting/log | other | 9 |",
        ], vec!["## Storage: s", "| old |", "| before |", "| after |"], 9),
        ("sparse", &runs[..], vec![
            "\n## Storage: s\n\n",
            "| checkout-2 | unknown | unknown | unknown | unknown | unknown | unknown | unknown |\n\
             | 02-checkout-3 | 17 | 0 | 0 | 0 | 17 | unknown | unknown |",
            "| expected-view | unknown | unknown | unknown | unknown | unknown | unknown | unknown |\n\
             | 07-edit | 0 | 0 | 0 | 21 | 21 | unknown | unknown |",
            "| pre-removed | unknown | unknown | unknown | unknown | unknown | unknown | unknown |",
            "| 09-removed | 9 | 0 | 0 | 0 | 9 | unknown | unknown |",
            "(checkout-2): unknown",
            "(checkout-3): unknown",
            "one small edit: unknown",
            "freed at once after one folder is removed: unknown",
            "| graph | pinned by |\n|---|---|\n| unknown | unknown |",
        ], vec!["## Storage: p", "| after |"], 4),
        ("sparse", &empty[..], vec![
            "first checkout: unknown",
            "(checkout-2): unknown",
            "(checkout-3): unknown",
            "one small edit: unknown",
            "freed at once after one folder is removed: unknown",
            "| graph | pinned by |\n|---|---|\n| unknown | unknown |",
        ], vec!["0 B"], 0),
        ("plain", &nine_runs[..], vec![
            "(checkout-9): unknown",
            "- one small edit: unknown\n- freed at once after one folder is removed: unknown",
        ], vec!["| edit |", "| expected-view |"], 0),
        ("given", &given_runs[..], vec![
            "first checkout: 10 B",
            "| 08-compare-level-4 | 40 | 0 | 0 | 0 | 40 | unknown | unknown |\n\
             | 09-expected-view | 41 | 0 | 0 | 0 | 41 | +1 | unknown |",
        ], vec!["| edit |", "| pre-removed |", "| removed |", "one small edit", "freed"], 3),
    ] {
        let text = render_storage_report(layout, input);
        for token in present {
            assert!(text.contains(token), "missing {token} in {text}");
        }
        for token in absent {
            assert!(!text.contains(token), "unexpected {token} in {text}");
        }
        assert_eq!(text.matches("| file | kind | bytes |").count(), listings, "{layout}");
        assert!(text.matches("one small edit").count() <= 1, "{layout}: {text}");
    }
}
