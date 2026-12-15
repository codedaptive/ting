mod integration {
    use cli_hook_fake::Probes;
    use cli_host_prompts::hook_plan;
    use serde_json::json;
    use shared::test_support::TempDir;

    #[test]
    fn rit_hook_plan_explores_the_indexed_payload_cwd_and_nothing_from_an_unindexed_one() {
        let indexed = TempDir::new("hook-plan-indexed");
        let unindexed = TempDir::new("hook-plan-unindexed");
        let mut probes = Probes::default();
        probes.initialized.insert(indexed.path.clone());
        // (case, payload cwd, the explore root expected)
        let rows = [("indexed payload cwd", &indexed.path, Some(&indexed.path)), ("unindexed payload cwd", &unindexed.path, None)];
        for (case, cwd, expected) in rows {
            let raw = json!({"prompt": "how does OrderStateMachine work?", "cwd": cwd}).to_string();
            let (gate, plan) = hook_plan(&unindexed.path, raw.as_bytes(), &probes).expect(case);
            assert_eq!(gate.prompt, "how does OrderStateMachine work?", "{case}");
            assert_eq!(plan.explore_root.as_ref(), expected, "{case}");
        }
    }
}

#[test]
fn prompt_conversion_follows_javascript_for_falsy_fields_arrays_and_objects() {
    use cli_hook_fake::Probes;
    use cli_host_prompts::hook_plan;
    use serde_json::json;
    let dir = shared::test_support::TempDir::new("hook-fields");
    let probes = Probes::default();
    for raw in [r#"{}"#, r#"{"prompt":null}"#, r#"{"prompt":false}"#, r#"{"prompt":0}"#, r#"{"prompt":""}"#] {
        assert!(hook_plan(&dir.path, raw.as_bytes(), &probes).is_none(), "{raw}");
    }
    let raw = json!({"prompt": ["trace", null, true, {}, [1e-7, 1e21, -0.0]]}).to_string();
    let (gate, _) = hook_plan(&dir.path, raw.as_bytes(), &probes).unwrap();
    assert_eq!(gate.prompt, "trace,,true,[object Object],1e-7,1e+21,0");
}
