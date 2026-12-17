// codechi:test rit
mod integration {
    use super::super::run_project_list::run_project_list;
    use ::builder::registry::{pin_project, register_project, RegisterOptions};
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;

    fn list(state: &TempDir, json: bool) -> (i32, String) {
        let mut out = Vec::new();
        let status = run_project_list(&state.path, json, &ASCII_GLYPHS, &mut out);
        (status, String::from_utf8(out).unwrap())
    }

    #[test]
    fn rit_empty_registry_lists_the_info_line_or_an_empty_projects_array() {
        let state = TempDir::new("project-list-empty");
        assert_eq!(list(&state, false), (0, "[i] No registered projects.\n".into()));
        assert_eq!(list(&state, true), (0, "{\n  \"projects\": []\n}\n".into()));
    }

    #[test]
    fn rit_registered_roots_list_as_text_and_json_sorted_by_root() {
        let state = TempDir::new("project-list-records");
        let (a, b) = (state.join("a"), state.join("b"));
        std::fs::create_dir(&a).unwrap();
        std::fs::create_dir(&b).unwrap();
        let seeded = RegisterOptions { seeded: true, common_dir: Some("/repo/.git".into()), ..RegisterOptions::default() };
        let b_rec = register_project(&state.path, &b, &seeded).unwrap();
        let a_rec = pin_project(&state.path, &a).unwrap();
        let (a, b) = (a.display(), b.display());
        let (a_at, b_at) = (a_rec.registered_at, b_rec.registered_at);
        assert_eq!(
            list(&state, false),
            (0, format!("{a}  pinned  registered {a_at}\n{b}  seeded  registered {b_at}  repo /repo/.git\n"))
        );
        let json = format!(
            "{{\n  \"projects\": [\n    {{\n      \"root\": \"{a}\",\n      \"commonDir\": null,\n      \"flags\": 1,\n      \
             \"registeredAt\": \"{a_at}\"\n    }},\n    {{\n      \"root\": \"{b}\",\n      \"commonDir\": \"/repo/.git\",\n      \
             \"flags\": 2,\n      \"registeredAt\": \"{b_at}\"\n    }}\n  ]\n}}\n"
        );
        assert_eq!(list(&state, true), (0, json));
    }
}
