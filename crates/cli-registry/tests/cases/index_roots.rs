use super::*;

#[test]
fn zit_tools_index_root_own_index_beats_a_subproject_index_in_every_form() {
    let tmp = TempDir::new("index-root-own");
    let repo = init_repo(&tmp.join("repo"));
    index_at(&repo, &["root.rs"]);
    index_at(&repo.join("src"), &["inner.rs"]);
    let path = repo.join("src/deep/missing");
    for form in FORMS {
        let projects = open_table();
        let slot = sentinel_slot();
        let request = wire_call(&path, &repo, json!({}), &projects);
        let result = answer("files", form, &request, &slot);
        assert!(text(&result).contains("root.rs"), "{form:?}: {}", text(&result));
        assert!(!text(&result).contains("inner.rs"), "{form:?}: {}", text(&result));
        assert_eq!(projects.roots(), [repo.clone()], "{form:?}");
        assert!(sentinel_kept(&slot), "{form:?}");
    }
}

#[test]
fn zit_tools_index_root_trusted_builder_refuses_an_ancestor_index_above_a_nested_repository() {
    let tmp = TempDir::new("index-root-nested-refused");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    let projects = open_table();
    let slot = sentinel_slot();
    let request = wire_call(&path, &outer, json!({}), &projects);
    let result = answer("files", Form::Session { has_builder: true }, &request, &slot);
    assert!(
        text(&result).starts_with(&format!("The project at {} isn't indexed", path.display())),
        "{}",
        text(&result)
    );
    assert!(projects.roots().is_empty());
    assert!(sentinel_kept(&slot));
}

#[test]
fn zit_tools_index_root_bare_and_untrusted_calls_keep_the_ancestor_index_above_a_nested_repository() {
    let tmp = TempDir::new("index-root-nested-kept");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    for form in [Form::Bare, Form::Session { has_builder: false }] {
        let projects = open_table();
        let slot = sentinel_slot();
        let request = wire_call(&path, &outer, json!({}), &projects);
        let result = answer("files", form, &request, &slot);
        assert!(text(&result).contains("outer.rs"), "{form:?}: {}", text(&result));
        assert_eq!(projects.roots(), [outer.clone()], "{form:?}");
        assert!(sentinel_kept(&slot), "{form:?}");
    }
}

#[test]
fn zit_tools_index_root_a_subproject_index_is_not_answered_without_the_worktrees_own_index() {
    let tmp = TempDir::new("index-root-sub-only");
    let repo = init_repo(&tmp.join("repo"));
    index_at(&repo.join("src"), &["inner.rs"]);
    let path = repo.join("src/deep/missing");
    for form in FORMS {
        let projects = open_table();
        let request = wire_call(&path, &repo, json!({}), &projects);
        let result = answer("files", form, &request, &sentinel_slot());
        assert!(
            text(&result).starts_with(&format!("The project at {} isn't indexed", path.display())),
            "{form:?}: {}",
            text(&result)
        );
        assert!(projects.roots().is_empty(), "{form:?}");
    }
}

#[test]
fn zit_tools_index_root_wire_keys_named_like_the_trusted_flag_choose_nothing() {
    let tmp = TempDir::new("index-root-forged");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    let projects = open_table();
    let forged_true = json!({"has_builder": true, "builder": true, "hasBuilder": true});
    let request = wire_call(&path, &outer, forged_true, &projects);
    let result = answer("files", Form::Session { has_builder: false }, &request, &sentinel_slot());
    assert!(text(&result).contains("outer.rs"), "{}", text(&result));
    assert_eq!(projects.roots(), [outer.clone()]);
    let projects = open_table();
    let forged_false = json!({"has_builder": false, "builder": false, "hasBuilder": false});
    let request = wire_call(&path, &outer, forged_false, &projects);
    let slot = sentinel_slot();
    let result = answer("files", Form::Session { has_builder: true }, &request, &slot);
    assert!(
        text(&result).starts_with(&format!("The project at {} isn't indexed", path.display())),
        "{}",
        text(&result)
    );
    assert!(projects.roots().is_empty());
    assert!(sentinel_kept(&slot));
}

#[test]
fn zit_tools_index_root_a_directory_outside_git_answers_from_its_index_in_every_form() {
    let tmp = TempDir::new("index-root-plain");
    let plain = tmp.join("plain");
    index_at(&plain, &["plain.rs"]);
    let path = plain.join("src/missing");
    for form in FORMS {
        let projects = open_table();
        let slot = sentinel_slot();
        let request = wire_call(&path, &plain, json!({}), &projects);
        let result = answer("files", form, &request, &slot);
        assert!(text(&result).contains("plain.rs"), "{form:?}: {}", text(&result));
        assert_eq!(projects.roots(), [plain.clone()], "{form:?}");
        assert!(sentinel_kept(&slot), "{form:?}");
    }
}

#[test]
#[cfg(unix)]
fn rebuild_probe_requires_a_finished_index_and_the_requested_folder() {
    let tmp = TempDir::new("rebuild-probe");
    let root = &tmp.path;
    let dir = root.join(graph_data::DEFAULT_INDEX_DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let lock = dir.join("rebuild.pid");
    assert!(!cli_registry::rebuilding(root, None));
    std::fs::write(&lock, r#"{"pid":1,"mode":"rebuild"}"#).unwrap();
    assert!(!cli_registry::rebuilding(root, None));
    index_at(root, &["a.rs"]);
    assert!(cli_registry::rebuilding(root, None));
    assert!(!cli_registry::rebuilding(root, Some(".custom")));
    std::fs::rename(&dir, root.join(".custom")).unwrap();
    assert!(cli_registry::rebuilding(root, Some(".custom")));
    assert!(!cli_registry::rebuilding(root, None));
}
