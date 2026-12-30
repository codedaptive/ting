// codechi:test rit
mod integration {
    use std::sync::Arc;
    use super::super::frontload::StoreProbes;
    use super::super::hook_plan::hook_plan;
    use index::{build_project_index, IndexOptions};
    use serde_json::json;
    use shared::test_support::TempDir;
    use std::time::Duration;
    use store::location::database_path;

    #[test]
    fn rit_hook_plan_explores_the_indexed_payload_cwd_and_nothing_from_an_unindexed_one() {
        let indexed = TempDir::new("hook-plan-indexed");
        std::fs::write(indexed.join("orders.ts"), "export class OrderStateMachine {}\n").unwrap();
        let options = IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() };
        let built =
            build_project_index(&indexed.path, &database_path(&indexed.path), &options, Duration::ZERO, &mut |_| {}, None)
                .unwrap();
        assert!(built.success, "{built:?}");
        let unindexed = TempDir::new("hook-plan-unindexed");
        let probes = StoreProbes {
            home: None,
            folder: None,
            built: Arc::new(|d, f| ::store::location::is_initialized_in(d, f)),
        };
        let rows = [("indexed payload cwd", &indexed.path, Some(&indexed.path)), ("unindexed payload cwd", &unindexed.path, None)];
        for (case, cwd, expected) in rows {
            let raw = json!({"prompt": "how does OrderStateMachine work?", "cwd": cwd}).to_string();
            let (gate, plan) = hook_plan(&unindexed.path, raw.as_bytes(), &probes).expect(case);
            assert_eq!(gate.prompt, "how does OrderStateMachine work?", "{case}");
            assert_eq!(plan.explore_root.as_ref(), expected, "{case}");
        }
    }
}
