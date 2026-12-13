use super::*;

pub(super) fn zit_overlay_open_refusals() {
    let f = fixture("overlay-refusals");
    let old = f._dir.path.join("old-overlay");
    let old_db = database_path(&old);
    std::fs::create_dir_all(old_db.parent().unwrap()).unwrap();
    std::fs::write(&old_db, b"not a Tessera index").unwrap();
    for (name, overlay, base, expected, path) in [
        (
            "missing-overlay",
            f._dir.path.join("missing"),
            f.base.clone(),
            "no index at",
            f._dir.path.join("missing"),
        ),
        (
            "plain-overlay",
            f.base.clone(),
            f.base.clone(),
            "is not an overlay",
            f.base.clone(),
        ),
        (
            "schema-version",
            old.clone(),
            f.base.clone(),
            "index format version",
            old,
        ),
        (
            "missing-base",
            f.overlay.clone(),
            f._dir.path.join("missing-base"),
            "no index at",
            f._dir.path.join("missing-base"),
        ),
    ] {
        let error = match IndexedProject::open_overlay(&overlay, &[base.clone()]) {
            Ok(_) => panic!(
                "{name}: accepted {} over {}",
                overlay.display(),
                base.display()
            ),
            Err(error) => error,
        };
        assert!(
            error.contains("Could not open the Ting database at"),
            "{name}: {error}"
        );
        assert!(
            error.contains(expected) && error.contains(&database_path(&path).display().to_string()),
            "{name}: {error}"
        );
    }
}

pub(super) fn zit_overlay_answers_callers_and_explore_through_the_opener() {
    use tool_explore::handlers::explore::handle_explore::handle_explore;
    use tool_nav::handlers::callers::handle_callers::handle_callers;
    use tool_support::project::open_indexed_project_over::open_indexed_project_over;
    use tool_support::project::with_indexed_project::with_indexed_project;

    let f = fixture("overlay-opener-tools");
    let handle = open_indexed_project_over(&f.overlay, &[f.base.clone()]).unwrap();
    let (callers, explore) = with_indexed_project(handle.as_ref(), |project| {
        (
            handle_callers(project, &args(json!({"symbol":"KeptUnique"})), None),
            handle_explore(project, &args(json!({"query":"BaseOnly OverlayOnly KeptUnique"})), None),
        )
    }).unwrap();
    for (result, expected) in [
        (callers, &["BaseOnly", "OverlayOnly"][..]),
        (explore, &["BaseOnly", "OverlayOnly", "KeptUnique"][..]),
    ] {
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{answer}");
        for name in expected {
            assert!(answer.contains(name), "missing {name}: {answer}");
        }
        assert!(!answer.contains("RemovedOnly"), "{answer}");
    }
}
