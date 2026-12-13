use super::*;

#[test]
fn rit_own_index_root_is_the_indexed_dir_for_a_structural_prompt_and_none_when_gated_out() {
    let tmp = indexed("hook-own-root", ORDERS_AMBIGUOUS);
    for (case, prompt, expected) in [
        ("structural prompt", "how does OrderStateMachine work?", Some(tmp.path.clone())),
        ("gated-out prompt", "yes", None),
    ] {
        let request = request(&tmp.path, payload(&tmp.path, prompt), json!(GlyphChoice::of(&ASCII_GLYPHS)));
        assert_eq!(PromptHookCliCommand::default().own_index_root(&request), expected, "{case}");
    }
}

#[test]
fn rit_own_index_root_probes_the_requests_folder() {
    let (custom, default) = (TempDir::new("hook-own-custom"), TempDir::new("hook-own-default"));
    for (dir, folder) in [(&custom, Some(".custom")), (&default, None)] {
        let db = store::location::database_path_in(&dir.path, folder);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        drop(store::Store::open_writer(&db).unwrap());
    }
    // (case, launch dir, the request's folder, the root expected)
    let rows = [
        ("custom index, custom folder", &custom.path, Some(".custom"), Some(custom.path.clone())),
        ("custom index, unset folder", &custom.path, None, None),
        ("default index, unset folder", &default.path, None, Some(default.path.clone())),
        ("default index, custom folder", &default.path, Some(".custom"), None),
    ];
    for (case, dir, folder, expected) in rows {
        let stdin = payload(dir, "how does OrderStateMachine work?");
        let request = CliCommandRequest {
            folder: folder.map(String::from),
            ..request(dir, stdin, json!(GlyphChoice::of(&ASCII_GLYPHS)))
        };
        assert_eq!(PromptHookCliCommand::default().own_index_root(&request), expected, "{case}");
    }
}

#[test]
fn rit_glyphs_that_are_not_a_glyph_choice_answer_nothing_with_exit_0() {
    let tmp = indexed("hook-bad-glyphs", ORDERS_AMBIGUOUS);
    assert!(hook(&tmp.path, "how does OrderStateMachine work?").contains(HIGH));
    let answer = answer(&tmp.path, payload(&tmp.path, "how does OrderStateMachine work?"), json!("unicode"));
    assert_eq!(answer, CliCommandAnswer { stdout: String::new(), stderr: String::new(), exit_code: 0 });
}

#[test]
fn a_plan_made_before_indexing_is_used_for_exactly_one_answer() {
    let tmp = TempDir::new("hook-once");
    let stdin = payload(&tmp.path, "how does OrderStateMachine work?");
    let request = request(&tmp.path, stdin, json!(GlyphChoice::of(&ASCII_GLYPHS)));
    let command = PromptHookCliCommand::default();
    assert_eq!(command.own_index_root(&request), None);
    index_orders(&tmp, ORDERS_AMBIGUOUS);
    assert_eq!(command.answer(&call(&request)).stdout, "");
    assert!(command.answer(&call(&request)).stdout.contains(HIGH));
}
