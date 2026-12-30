// codechi:test rit
//! Opening indexed projects over an explicit base stack.

use serde_json::json;
use shared::test_support::TempDir;
use shared::{Language, NodeKind};
use store::location::database_path;
use store::{LayeredStore, Store, StoreBatch};
use tool_support::project::open_indexed_project::open_indexed_project;
use tool_support::project::open_indexed_project_over::open_indexed_project_over;
use tool_support::project::test_project::TestProject;
use tool_support::project::with_indexed_project::with_indexed_project;

use crate::indexed_repo::fixture_slot::fixture_slot;
use crate::project::{file, node};

#[test]
fn zit_plain_index_opens_as_today_with_no_stack() {
    let project = TestProject::new("opener-over-plain", &[("a.rs", Language::Rust, 2)], false);
    for handle in [
        open_indexed_project_over(project.root(), &[]).unwrap(),
        open_indexed_project(project.root()).unwrap(),
    ] {
        assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().store().counts().unwrap().nodes), Some(2));
    }
    let missing = TempDir::new("opener-over-missing");
    let Err(error) = open_indexed_project_over(&missing.path, &[]) else {
        panic!("opened a root with no index");
    };
    assert!(error.starts_with("Could not open the Ting database"), "{error}");
}

mod zit_stale_pin_answers_guidance {
    use super::*;

    fn check(case: &str) {
        let _slot = fixture_slot();
        let nodes = [node("target", NodeKind::Function, "Target", "base.rs", 1)];
        let base = TestProject::with_rows("opener-over-stale", &nodes, &[], &[file("base.rs")], false);
        let overlay = TempDir::new("opener-over-layer");
        let layer = LayeredStore::create(
            &database_path(&overlay.path),
            Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
        ).unwrap();
        layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        let overlay_writes = layer.write_count().unwrap();
        drop(layer);
        let writer = Store::open_writer(&database_path(base.root())).unwrap();
        let nodes = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
        writer.finish_index_job(&StoreBatch { nodes: &nodes, files: &[file("later.rs")], ..StoreBatch::default() }, &[], 0).unwrap();
        writer.close().unwrap();
        let base_writes = Store::open_reader(&database_path(base.root())).unwrap().write_count().unwrap();

        let folder = overlay.path.canonicalize().unwrap().display().to_string();
        let base_folder = base.root().canonicalize().unwrap().display().to_string();
        let guidance = format!("The index layer for {folder} is being brought up to date over its base's new revision, so it has no answer yet: call again shortly.");
        let detail = format!("query not run: the index layer for {folder} is being brought up to date over its base's new revision");
        let handle = open_indexed_project_over(&overlay.path, &[base.root().to_path_buf()]).unwrap();
        let result = with_indexed_project(handle.as_ref(), |project| {
            match case {
                "callers-text" => tool_nav::handlers::callers::handle_callers::handle_callers(
                    project, json!({"symbol":"Target"}).as_object().unwrap(), None,
                ),
                "callers-json" => tool_nav::handlers::callers::handle_callers::handle_callers(
                    project, json!({"symbol":"Target","format":"json"}).as_object().unwrap(), None,
                ),
                "explore-text" => tool_explore::handlers::explore::handle_explore::handle_explore(
                    project, json!({"query":"Target"}).as_object().unwrap(), None,
                ),
                "impact-text" => tool_nav::handlers::impact::handle_impact::handle_impact(
                    project, json!({"symbol":"Target"}).as_object().unwrap(), None,
                ),
                "orphans-json" => tool_orphans::handlers::orphans::handle_orphans(
                    project, json!({"base":"main","format":"json"}).as_object().unwrap(), None,
                ),
                _ => unreachable!(),
            }
        }).unwrap();
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{case}: {answer}");
        for old in ["rebuild the overlay", "Tool execution failed"] {
            assert!(!answer.contains(old), "{case}: {answer}");
        }
        if matches!(case, "callers-json" | "orphans-json") {
            let value: serde_json::Value = serde_json::from_str(answer).unwrap();
            assert_eq!(value.as_object().unwrap().len(), 3, "{answer}");
            assert!(answer.find("\"message\"") < answer.find("\"completeness\""));
            assert!(answer.find("\"completeness\"") < answer.find("\"indexState\""));
            assert_eq!(value["message"], guidance);
            assert_eq!(value["completeness"]["complete"], false);
            assert_eq!(value["completeness"]["reasons"], json!([{ "kind": "not-run", "detail": detail }]));
            assert_eq!(value["indexState"], json!([
                { "folder": folder, "revision": null, "writes": overlay_writes },
                { "folder": base_folder, "revision": null, "writes": base_writes },
            ]));
        } else {
            let lines: Vec<_> = answer.lines().collect();
            let judged = matches!(case, "callers-text" | "impact-text");
            assert_eq!(lines.len(), if judged { 5 } else { 4 }, "{answer}");
            assert_eq!(lines[0], guidance, "{answer}");
            assert_eq!(lines[1], "", "{answer}");
            if judged {
                assert_eq!(lines[2], format!("May be missing edges: {detail}"), "{answer}");
            }
            assert_eq!(lines[lines.len() - 2], format!("Index: no revision write {overlay_writes}"), "{answer}");
            assert_eq!(lines[lines.len() - 1], format!("Index: no revision write {base_writes}"), "{answer}");
        }
    }

    macro_rules! rows {
        ($($name:ident: $case:literal),+ $(,)?) => {
            $(#[test] fn $name() { check($case); })+
        };
    }
    rows!(
        callers_text: "callers-text", callers_json: "callers-json", explore_text: "explore-text",
        impact_text: "impact-text", orphans_json: "orphans-json",
    );
}

mod zit_three_layer_stale_names_the_behind_layer {
    use super::*;
    use store::schema::INDEXED_AT_COMMIT_KEY;

    fn check(middle_behind: bool, json_format: bool) {
        let _slot = fixture_slot();
        let nodes = [node("target", NodeKind::Function, "Target", "base.rs", 1)];
        let base = TestProject::with_rows("stale-three-base", &nodes, &[], &[file("base.rs")], false);
        let middle = TempDir::new("stale-three-middle");
        let top = TempDir::new("stale-three-top");
        let writer = Store::open_writer(&database_path(base.root())).unwrap();
        writer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "base-1")], 0).unwrap();
        writer.close().unwrap();

        let middle_layer = LayeredStore::create(
            &database_path(&middle.path),
            Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
        ).unwrap();
        middle_layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "middle-1")], 0).unwrap();
        let top_layer = LayeredStore::create(&database_path(&top.path), Box::new(middle_layer)).unwrap();
        top_layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "top-1")], 0).unwrap();
        drop(top_layer);

        let changed = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
        let changed_files = [file("later.rs")];
        let batch = StoreBatch { nodes: &changed, files: &changed_files, ..StoreBatch::default() };
        if middle_behind {
            let writer = Store::open_writer(&database_path(base.root())).unwrap();
            writer.finish_index_job(&batch, &[(INDEXED_AT_COMMIT_KEY, "base-2")], 0).unwrap();
            writer.close().unwrap();
        } else {
            let writer = LayeredStore::open(
                &database_path(&middle.path),
                Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
            ).unwrap();
            writer.finish_index_job(&batch, &[(INDEXED_AT_COMMIT_KEY, "middle-2")], 0).unwrap();
        }

        let top_folder = top.path.canonicalize().unwrap().display().to_string();
        let middle_folder = middle.path.canonicalize().unwrap().display().to_string();
        let base_folder = base.root().canonicalize().unwrap().display().to_string();
        let (folder, revision) = if middle_behind { (&middle_folder, "base-2") } else { (&top_folder, "middle-2") };
        let guidance = format!("The index layer for {folder} is being brought up to date over its base's new revision {revision}, so it has no answer yet: call again shortly.");
        let detail = format!("query not run: the index layer for {folder} is being brought up to date over its base's new revision {revision}");
        let handle = open_indexed_project_over(&top.path, &[middle.path.clone(), base.root().to_path_buf()]).unwrap();
        let call = |args: serde_json::Value| with_indexed_project(handle.as_ref(), |project| {
            tool_nav::handlers::callers::handle_callers::handle_callers(project, args.as_object().unwrap(), None)
        }).unwrap();
        let json_result = call(json!({"symbol":"Target", "format":"json"}));
        assert!(!json_result.is_error, "{}", json_result.content[0].text);
        let value: serde_json::Value = serde_json::from_str(&json_result.content[0].text).unwrap();
        let folders: Vec<_> = value["indexState"].as_array().unwrap().iter().map(|state| state["folder"].as_str().unwrap()).collect();
        assert_eq!(folders, [top_folder.as_str(), middle_folder.as_str(), base_folder.as_str()]);
        if json_format {
            assert_eq!(value["message"], guidance);
            assert_eq!(value["completeness"]["reasons"], json!([{ "kind": "not-run", "detail": detail }]));
        } else {
            let result = call(json!({"symbol":"Target"}));
            assert!(!result.is_error, "{}", result.content[0].text);
            let lines: Vec<_> = result.content[0].text.lines().collect();
            assert_eq!(lines[0], guidance);
            assert_eq!(lines[2], format!("May be missing edges: {detail}"));
        }
    }

    macro_rules! rows {
        ($($name:ident: $middle:literal, $json:literal);+ $(;)?) => {
            $(#[test] fn $name() { check($middle, $json); })+
        };
    }
    rows!(
        middle_behind_text: true, false;
        middle_behind_json: true, true;
        top_behind_text: false, false;
        top_behind_json: false, true;
    );
}
