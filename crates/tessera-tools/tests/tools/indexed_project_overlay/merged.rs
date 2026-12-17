use super::*;

pub(super) fn zit_overlay_tools_answer_merged_rows() {
    use tool_explore_controller::handle_explore::handle_explore;
    use tool_grep_query::handle_grep;
    use tool_nav_calls::callees::handle_callees::handle_callees;
    use tool_nav_calls::callers::handle_callers::handle_callers;
    use tool_nav_files::files::handle_files::handle_files;
    use tool_nav_impact::impact::handle_impact::handle_impact;
    use tool_node_handler::handle_node::handle_node;

    let f = fixture("overlay-tools");
    let project = IndexedProject::open_overlay(&f.overlay, &[f.base.clone()]).unwrap();
    let rows = [
        (
            "explore",
            handle_explore(
                &project,
                &args(json!({"query":"BaseOnly OverlayOnly KeptUnique"})),
                None,
            ),
            vec!["BaseOnly", "OverlayOnly", "KeptUnique"],
        ),
        (
            "node-base",
            handle_node(&project, &args(json!({"symbol":"BaseOnly"})), None),
            vec!["BaseOnly", "base.rs"],
        ),
        (
            "node-overlay",
            handle_node(&project, &args(json!({"symbol":"OverlayOnly"})), None),
            vec!["OverlayOnly", "new.rs"],
        ),
        (
            "node-replaced",
            handle_node(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["KeptUnique", "modified.rs:3"],
        ),
        (
            "callers",
            handle_callers(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["BaseOnly", "OverlayOnly"],
        ),
        (
            "callees",
            handle_callees(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["BaseOnly"],
        ),
        (
            "impact",
            handle_impact(&project, &args(json!({"symbol":"KeptUnique"})), None),
            vec!["BaseOnly", "OverlayOnly"],
        ),
        (
            "files",
            handle_files(&project, &args(json!({"format":"flat"})), None),
            vec!["base.rs", "modified.rs", "new.rs"],
        ),
        (
            "grep",
            handle_grep(&project, &args(json!({"pattern":"marker"})), None),
            vec!["base.rs", "modified.rs", "new.rs"],
        ),
    ];
    for (name, result, visible) in rows {
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{name}: {answer}");
        for token in visible {
            assert!(answer.contains(token), "{name}: missing {token}: {answer}");
        }
        for token in ["RemovedOnly", "DeletedOnly", "deleted.rs"] {
            assert!(
                !answer.contains(token),
                "{name}: unexpected {token}: {answer}"
            );
        }
    }
    for symbol in ["RemovedOnly", "DeletedOnly"] {
        let result = handle_node(&project, &args(json!({"symbol":symbol})), None);
        assert!(
            result.content[0].text.contains(&format!("No symbol \"{symbol}\" found in the index")),
            "node-{symbol}: {}",
            result.content[0].text
        );
    }

    use tool_orphans_model::OrphansStore;
    use tool_support_edges::store_over;
    use tool_support_diff::{ChangeStatus, ChangedFile, LineRange};
    let changed = ChangedFile {
        path: "base.rs".into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![LineRange {
            start: 1,
            end: 1,
            deletion: false,
        }],
        hunks: vec![],
        ranges_unread: false,
    };
    let blast = tool_blast_radius::blast_radius(
        &store_over(project.graph().store()),
        vec![changed],
        "fixture",
        Some(1),
        false,
    )
    .unwrap();
    let blast_ids: BTreeSet<&str> = blast
        .impacted
        .iter()
        .map(|hit| hit.node.id.as_str())
        .collect();
    let orphans = tool_orphans_store::orphans_store_over(project.graph().store(), reference_data::reference_name_tail);
    let uses = orphans.incoming_uses(&["base".into()]).unwrap();
    let orphan_ids: BTreeSet<&str> = uses.iter().map(|usage| usage.source.as_str()).collect();
    for (name, ids) in [("blast", blast_ids), ("orphans", orphan_ids)] {
        assert!(
            ids.contains("new") && ids.contains("kept-new") && ids.contains("base-caller"),
            "{name}: {ids:?}"
        );
        assert!(
            !ids.contains("removed") && !ids.contains("deleted"),
            "{name}: {ids:?}"
        );
    }
}
