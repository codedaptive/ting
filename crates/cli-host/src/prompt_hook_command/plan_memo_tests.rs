// codechi:test rit
//! `PlanMemo`: a kept plan is taken once, and only by a request with the same key.

use std::path::PathBuf;

use server_core::protocol::CliCommandRequest;

use super::frontload::FrontloadPlan;
use super::gate::Gate;
use super::plan_memo::PlanMemo;
use super::planned::Planned;

fn request(launch_dir: &str, stdin: &str, folder: Option<&str>) -> CliCommandRequest {
    CliCommandRequest {
        command: "prompt-hook".into(),
        args: Vec::new(),
        launch_dir: launch_dir.into(),
        start: launch_dir.into(),
        start_is_root: false,
        folder: folder.map(Into::into),
        glyphs: serde_json::Value::Null,
        env: Default::default(),
        stdin: Some(stdin.into()),
    }
}

fn work_plan() -> FrontloadPlan {
    FrontloadPlan { explore_root: Some("/work".into()), nudge_projects: vec!["/work/api".into()], via_sub_scan: true }
}

fn planned() -> Planned {
    let gate = Gate { prompt: "how does Foo work".into(), keyworded: true, code_tokens: Vec::new(), prose_words: Vec::new() };
    Some((gate, work_plan()))
}

/// What a taken plan is, compared by value: the outer None (nothing taken), Some(None) (a kept None plan), or the
/// gate's prompt and the front-load plan.
fn shape(taken: Option<Planned>) -> Option<Option<(String, FrontloadPlan)>> {
    taken.map(|planned| planned.map(|(gate, plan)| (gate.prompt, plan)))
}

#[test]
fn zut_take_returns_the_kept_plan_once_for_the_same_key() {
    let home = || Some(PathBuf::from("/home/u"));
    let kept_request = request("/work", "{\"prompt\":\"how does Foo work\"}", Some("/data"));
    let kept = Some(Some(("how does Foo work".to_string(), work_plan())));
    // (row, the plan kept, the request and home taken with, what take returns)
    let rows: Vec<(&str, Planned, CliCommandRequest, Option<PathBuf>, Option<Option<(String, FrontloadPlan)>>)> = vec![
        ("same key", planned(), kept_request.clone(), home(), kept.clone()),
        ("other stdin", planned(), request("/work", "{\"prompt\":\"other\"}", Some("/data")), home(), None),
        ("other launch_dir", planned(), request("/elsewhere", "{\"prompt\":\"how does Foo work\"}", Some("/data")), home(), None),
        ("other folder", planned(), request("/work", "{\"prompt\":\"how does Foo work\"}", Some("/other")), home(), None),
        ("no folder", planned(), request("/work", "{\"prompt\":\"how does Foo work\"}", None), home(), None),
        ("other home", planned(), kept_request.clone(), Some(PathBuf::from("/home/v")), None),
        ("no home", planned(), kept_request.clone(), None, None),
        ("kept None plan", None, kept_request.clone(), home(), Some(None)),
    ];
    let mut failures = Vec::new();
    for (row, plan, taken_request, taken_home, expected) in rows {
        let memo = PlanMemo::default();
        memo.keep(&kept_request, home(), plan);
        let first = shape(memo.take(&taken_request, taken_home.clone()));
        if first != expected {
            failures.push(format!("{row}: first take {first:?}, expected {expected:?}"));
        }
        let second = shape(memo.take(&taken_request, taken_home));
        if second.is_some() {
            failures.push(format!("{row}: second take {second:?}, expected None"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
