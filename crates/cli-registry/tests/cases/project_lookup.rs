use super::*;

#[test]
fn zit_answers_from_the_nearest_index_through_the_servers_table() {
    let project = TestProject::new("tool-call", &[("src/a.rs", Language::Rust, 2)], false);
    let projects = indexed();
    let inside = project.root().join("src");
    // The status measurement is injected: the owner is not reached, and the admission is the table's.
    let status_answer: ProjectAnswer = |project, args, mismatch| {
        handle_status_with_measure(project, args, mismatch, |_, _, _| Ok(None))
    };
    let status = ProjectTool {
        name: "status",
        definition: status_definition,
        answer: status_answer,
        worktree_notice: false,
    }
    .call_with_answer(
        &tool_call(&inside, project.root(), Map::new(), projects.clone()),
        false,
        status_answer,
    )
    .unwrap();
    assert!(
        text(&status).starts_with("**Ting Status**\n\n**Files indexed:** 1\n"),
        "{}",
        text(&status)
    );
    let files = call(
        "files",
        &inside,
        project.root(),
        json!({"format": "flat"}),
        projects.clone(),
    )
    .unwrap();
    // The whole text proves which index answered: its one file, and nothing listed after it.
    assert_eq!(
        text(&files),
        "**Files (1)**\n\n- src/a.rs (rust, 2 symbols)\n\nIndex: no revision write 1"
    );
    assert_eq!(projects.roots(), [project.root().to_path_buf()]);
}

#[test]
fn zit_no_index_is_the_not_indexed_text_and_opens_nothing() {
    let dir = TempDir::new("tool-call-none");
    let projects = indexed();
    let result = call(
        "files",
        &dir.path,
        &dir.path,
        json!({}),
        projects.clone(),
    )
    .unwrap();
    assert!(!result.is_error);
    assert!(text(&result).starts_with(&format!(
        "The project at {} isn't indexed",
        dir.path.display()
    )));
    assert!(projects.roots().is_empty());
}

#[test]
fn zit_an_index_outside_the_anchor_is_refused_before_anything_else() {
    let project = TestProject::new("tool-call-outside", &[("a.rs", Language::Rust, 1)], false);
    let elsewhere = PathBuf::from("/nonexistent-anchor");
    let result = call(
        "files",
        project.root(),
        &elsewhere,
        json!({"path": 5}),
        indexed(),
    )
    .unwrap();
    assert!(!result.is_error);
    assert!(text(&result).starts_with("This Ting session answers only for the repository"));
}

#[test]
fn zit_a_bad_path_argument_is_refused_before_the_index_is_looked_for() {
    let dir = TempDir::new("tool-call-bad-path");
    let result = call(
        "files",
        &dir.path,
        &dir.path,
        json!({"pattern": []}),
        indexed(),
    )
    .unwrap();
    assert!(result.is_error);
    assert_eq!(text(&result), "Error: pattern must be a string");
}
