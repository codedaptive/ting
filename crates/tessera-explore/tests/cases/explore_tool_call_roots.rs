use super::*;

#[test]
fn tools_index_root_explore_answers_from_the_worktrees_own_index_in_every_form() {
    let tmp = TempDir::new("index-root-explore-own");
    let repo = init_repo(&tmp.join("repo"));
    index_at(&repo, &["root.rs"]);
    index_at(&repo.join("src"), &["inner.rs"]);
    let path = repo.join("src/deep/missing");
    for form in FORMS {
        let projects = open_table();
        let slot = sentinel_slot();
        let request = wire_call(&path, &repo, json!({"query": "root"}), &projects);
        let result = answer(cli_registry::tool_registry().get("explore").unwrap(), form, &request, &slot);
        assert!(!result.content[0].text.starts_with("The project at"), "{form:?}");
        assert_eq!(projects.roots(), [repo.clone()], "{form:?}");
        assert!(sentinel_kept(&slot), "{form:?}");
    }
}

#[test]
fn tools_index_root_explore_refuses_an_ancestor_above_a_nested_repository_only_for_a_trusted_builder() {
    let tmp = TempDir::new("index-root-explore-nested");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    for form in [Form::Bare, Form::Session { has_builder: false }] {
        let projects = open_table();
        let request = wire_call(&path, &outer, json!({"query": "outer"}), &projects);
        answer(cli_registry::tool_registry().get("explore").unwrap(), form, &request, &sentinel_slot());
        assert_eq!(projects.roots(), [outer.clone()], "{form:?}");
    }
    let projects = open_table();
    let request = wire_call(&path, &outer, json!({"query": "outer"}), &projects);
    let result = answer(cli_registry::tool_registry().get("explore").unwrap(), Form::Session { has_builder: true }, &request, &sentinel_slot());
    assert!(
        result.content[0].text.starts_with(&format!("The project at {} isn't indexed", path.display())),
        "{}",
        result.content[0].text
    );
    assert!(projects.roots().is_empty());
}

#[test]
fn tools_index_root_explore_wire_keys_named_like_the_trusted_flag_choose_nothing() {
    let tmp = TempDir::new("index-root-explore-forged");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    let projects = open_table();
    let forged_true = json!({"query": "outer", "has_builder": true, "builder": true});
    let request = wire_call(&path, &outer, forged_true, &projects);
    answer(cli_registry::tool_registry().get("explore").unwrap(), Form::Session { has_builder: false }, &request, &sentinel_slot());
    assert_eq!(projects.roots(), [outer.clone()]);
    let projects = open_table();
    let forged_false = json!({"query": "outer", "has_builder": false, "builder": false});
    let request = wire_call(&path, &outer, forged_false, &projects);
    let slot = sentinel_slot();
    let result = answer(cli_registry::tool_registry().get("explore").unwrap(), Form::Session { has_builder: true }, &request, &slot);
    assert!(
        result.content[0].text.starts_with(&format!("The project at {} isn't indexed", path.display())),
        "{}",
        result.content[0].text
    );
    assert!(projects.roots().is_empty());
    assert!(sentinel_kept(&slot));
}
