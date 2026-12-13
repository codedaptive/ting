use super::*;

pub(super) fn file_view(case: &str) {
    let fixture = project(case != "full");
    let path = match case {
        "line" => "outside/b.rs:3",
        "present" => "inside/notes.md",
        "nowhere" => "nowhere/x.rs",
        _ => "outside/b.rs",
    };
    let result = handle_file_view(&fixture.open(), path, None, None, false);
    assert!(!result.is_error);
    let text = &result.content[0].text;
    if matches!(case, "present" | "full" | "nowhere") {
        assert_eq!(
            text,
            &format!("No indexed file matches \"{path}\". Ting indexes source files; configs/docs it doesn't parse won't appear — Read those directly.\n\nIndex: no revision write 1"),
            "{case}"
        );
    } else {
        assert_eq!(text, &format!("{}\n\nIndex: no revision write 1", outside_folder_text("outside/b.rs")), "{case}");
    }
}

pub(super) fn partial_folder_files_outside() {
    let fixture = project(true);
    let args = json!({"path": "outside"}).as_object().unwrap().clone();
    let result = handle_files(&fixture.open(), &args, None);
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("{}\n\nIndex: no revision write 1", outside_folder_text("outside")));
}

pub(super) fn partial_folder_grep_outside() {
    let fixture = project(true);
    let args = json!({"pattern": "alpha", "in": "outside"})
        .as_object()
        .unwrap()
        .clone();
    let result = handle_grep(&fixture.open(), &args, None);
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("{}\n\nIndex: no revision write 1", outside_folder_text("outside")));
}

pub(super) fn symbol_answer(case: &str) {
    let fixture = project(true);
    let args = json!({"symbol": "alpha", "file": "outside/b.rs"})
        .as_object()
        .unwrap()
        .clone();
    let project = fixture.open();
    let result = match case {
        "callers" => handle_callers(&project, &args, None),
        "impact" => handle_impact(&project, &args, None),
        _ => unreachable!(),
    };
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(
        text.contains(&outside_folder_text("outside/b.rs")),
        "{case}: {text}"
    );
    assert!(!text.contains("no definition of"), "{case}: {text}");
}

pub(super) fn partial_folder_explore_outside() {
    let fixture = project(true);
    let args = json!({"query": "outside/b.rs"})
        .as_object()
        .unwrap()
        .clone();
    let result = handle_explore(&fixture.open(), &args, None);
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(
        text.contains(&outside_folder_text("outside/b.rs")),
        "{text}"
    );
    assert!(!text.contains("No indexed file uniquely matches"), "{text}");
}
