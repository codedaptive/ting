use super::*;

pub(super) fn rit_callers_and_impact_keep_outside_results_while_node_and_callees_ignore_focus() {
    let repo = repo("rework-focus-impact");
    let callers = text(
        &repo,
        "callers",
        json!({"symbol":"leaf"}),
        &["peripheral"],
    );
    assert!(
        callers.starts_with("**Callers of leaf (0 found)**\n\n"),
        "{callers}"
    );
    assert!(callers.contains("## Outside focus (2)"), "{callers}");
    assert!(
        callers.contains("- first (function) - src/core.rs:2"),
        "{callers}"
    );
    assert!(
        callers.contains("- second (function) - src/core.rs:3"),
        "{callers}"
    );
    assert_eq!(
        text(
            &repo,
            "callers",
            json!({"symbol":"leaf", "scope":"repo"}),
            &["peripheral"]
        ),
        callers
    );
    let impact = text(
        &repo,
        "impact",
        json!({"symbol":"leaf", "depth":1}),
        &["peripheral"],
    );
    assert!(
        impact.starts_with("No impact found in the index for \"leaf\""),
        "{impact}"
    );
    assert!(
        impact.contains("## Outside focus (3)\n\n**src/core.rs:**"),
        "{impact}"
    );
    assert_eq!(
        text(
            &repo,
            "impact",
            json!({"symbol":"leaf", "depth":1, "scope":"repo"}),
            &["peripheral"]
        ),
        impact
    );
    for tool in ["node", "callees"] {
        let args = json!({"symbol":"first"});
        assert_eq!(
            text(&repo, tool, args.clone(), &["peripheral"]),
            repo.text(tool, args)
        );
    }
    let _status = status_calls();
    for tool in ["status", "files"] {
        let focused = text(&repo, tool, json!({}), &["peripheral"]);
        let unfocused = repo.text(tool, json!({}));
        if tool == "status" {
            // Two unknown measurements must not pass the focus equality check.
            assert!(
                unfocused.contains("\n**Changes since index:** 0 added, 0 modified, 0 removed\n"),
                "{unfocused}"
            );
        }
        assert_eq!(focused, unfocused);
    }
}

pub(super) fn rit_fractional_neighbour_limit_retains_the_number_in_the_notice() {
    let repo = repo("rework-fraction");
    let answer = repo.text("callers", json!({"symbol":"leaf", "limit":1.5}));
    assert!(
        answer.starts_with("**Callers of leaf (1 found)**"),
        "{answer}"
    );
    assert!(
        answer.ends_with("\n\n> Showing 1.5 of 2 callers; pass `limit` (up to 100) to widen.\n\nMay be missing edges: cut short by the limit of 1.5\nIndex: no revision write 1"),
        "{answer}"
    );
    let callees = repo.text("callees", json!({"symbol":"first", "limit":1.5}));
    assert!(!callees.contains("Showing"), "{callees}");
}
