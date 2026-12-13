use super::*;

pub(super) fn rit_a_worktree_answers_from_its_own_index_not_a_subproject_index_in_every_form() {
    let tmp = TempDir::new("tool-index-root-own");
    let repo = tmp.join("repo");
    git_init(&repo);
    index_dir(&repo, &[("root.rs", "fn root() {}\n")]);
    index_dir(&repo.join("src"), &[("inner.rs", "fn inner() {}\n")]);
    let path = repo.join("src/deep/missing");
    for tool in TOOLS {
        for form in FORMS {
            let projects = open_table();
            let result = answer(tool, form, &path, &repo, json!({"query": "root"}), &projects);
            let text = &result.content[0].text;
            if tool == "files" {
                assert!(text.contains("root.rs") && !text.contains("inner.rs"), "{form:?}: {text}");
            }
            assert_eq!(projects.roots(), [repo.clone()], "{tool} {form:?}");
        }
    }
}

pub(super) fn rit_a_trusted_builder_session_refuses_an_index_above_a_nested_repository_and_opens_nothing() {
    let tmp = TempDir::new("tool-index-root-nested");
    let outer = tmp.join("outer");
    git_init(&outer);
    index_dir(&outer, &[("outer.rs", "fn outer() {}\n")]);
    let inner = outer.join("inner");
    git_init(&inner);
    let path = inner.join("src/missing");
    for tool in TOOLS {
        for form in FORMS {
            let projects = open_table();
            let result = answer(tool, form, &path, &outer, json!({"query": "outer"}), &projects);
            let text = &result.content[0].text;
            if matches!(form, Form::Session { has_builder: true }) {
                assert!(
                    text.starts_with(&format!("The project at {} isn't indexed", path.display())),
                    "{tool} {form:?}: {text}"
                );
                assert!(projects.roots().is_empty(), "{tool} {form:?}");
            } else {
                assert_eq!(projects.roots(), [outer.clone()], "{tool} {form:?}");
            }
        }
    }
}
