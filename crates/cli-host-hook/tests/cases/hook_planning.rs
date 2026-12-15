use super::*;

#[test]
fn rit_own_index_root_is_the_indexed_dir_for_a_structural_prompt_and_none_when_gated_out() {
    let root = Path::new("/work");
    for (case, prompt, expected) in [
        ("structural prompt", "how does OrderStateMachine work?", Some(root.to_path_buf())),
        ("gated-out prompt", "yes", None),
    ] {
        let request = request(root, payload(root, prompt), json!(GlyphChoice::of(&ASCII_GLYPHS)));
        assert_eq!(command().own_index_root(&request), expected, "{case}");
    }
}

#[test]
fn rit_own_index_root_probes_the_requests_folder() {
    let custom = PathBuf::from("/custom");
    let default = PathBuf::from("/work");
    // (case, launch dir, the request's folder, the root expected)
    let rows = [
        ("custom index, custom folder", &custom, Some(".custom"), Some(custom.clone())),
        ("custom index, unset folder", &custom, None, None),
        ("default index, unset folder", &default, None, Some(default.clone())),
        ("default index, custom folder", &default, Some(".custom"), None),
    ];
    for (case, dir, folder, expected) in rows {
        let stdin = payload(dir, "how does OrderStateMachine work?");
        let request = CliCommandRequest {
            folder: folder.map(String::from),
            ..request(dir, stdin, json!(GlyphChoice::of(&ASCII_GLYPHS)))
        };
        assert_eq!(command().own_index_root(&request), expected, "{case}");
    }
}

#[test]
fn rit_glyphs_that_are_not_a_glyph_choice_answer_nothing_with_exit_0() {
    let root = Path::new("/work");
    assert!(hook(root, "how does OrderStateMachine work?").contains(HIGH));
    let answer = answer(root, payload(root, "how does OrderStateMachine work?"), json!("unicode"));
    assert_eq!(answer, CliCommandAnswer { stdout: String::new(), stderr: String::new(), exit_code: 0 });
}

#[test]
fn a_plan_made_before_indexing_is_used_for_exactly_one_answer() {
    let root = Path::new("/work");
    let stdin = payload(root, "how does OrderStateMachine work?");
    let request = request(root, stdin, json!(GlyphChoice::of(&ASCII_GLYPHS)));
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let observed = ready.clone();
    let command = PromptHookCliCommand::new(move |_, _| {
        let mut probes = Probes::default();
        if observed.load(std::sync::atomic::Ordering::SeqCst) { probes.initialized.insert("/work".into()); }
        Box::new(probes)
    }, |_, _| Box::new(orders()));
    assert_eq!(command.own_index_root(&request), None);
    ready.store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(command.answer(&call(&request)).stdout, "");
    assert!(command.answer(&call(&request)).stdout.contains(HIGH));
}
