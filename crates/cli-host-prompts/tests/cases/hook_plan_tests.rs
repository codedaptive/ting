// `hook_plan` probes for real through `StoreProbes`, over an index the index lane builds (rit_).
mod integration {
    use cli_host_frontload::StoreProbes;
    use cli_host_prompts::hook_plan;
    use index::{build_project_index, IndexOptions};
    use serde_json::json;
    use shared::test_support::TempDir;
    use std::time::Duration;
    use store::location::database_path;

    #[test]
    fn rit_hook_plan_explores_the_indexed_payload_cwd_and_nothing_from_an_unindexed_one() {
        let indexed = TempDir::new("hook-plan-indexed");
        std::fs::write(indexed.join("orders.ts"), "export class OrderStateMachine {}\n").unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built =
            build_project_index(&indexed.path, &database_path(&indexed.path), &options, Duration::ZERO, &mut |_| {}, None)
                .unwrap();
        assert!(built.success, "{built:?}");
        let unindexed = TempDir::new("hook-plan-unindexed");
        let probes = StoreProbes { home: None, folder: None };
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
    use cli_host_frontload::StoreProbes;
    use cli_host_prompts::hook_plan;
    use serde_json::json;
    let dir = shared::test_support::TempDir::new("hook-fields");
    let probes = StoreProbes { home: None, folder: None };
    for raw in [r#"{}"#, r#"{"prompt":null}"#, r#"{"prompt":false}"#, r#"{"prompt":0}"#, r#"{"prompt":""}"#] {
        assert!(hook_plan(&dir.path, raw.as_bytes(), &probes).is_none(), "{raw}");
    }
    let raw = json!({"prompt": ["trace", null, true, {}, [1e-7, 1e21, -0.0]]}).to_string();
    let (gate, _) = hook_plan(&dir.path, raw.as_bytes(), &probes).unwrap();
    assert_eq!(gate.prompt, "trace,,true,[object Object],1e-7,1e+21,0");
}
