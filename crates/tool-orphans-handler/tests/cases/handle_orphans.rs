use ccvcslib::Vcs;
use project_fake::FakeProject;
use serde_json::{json, Map, Value};
use tool_orphans_fake::{FakeIo, FakeStore};
use tool_orphans_handler::handle_orphans;
use tool_protocol::{ProjectHandle, ToolResult};

pub(super) fn fixture_answer(project: &dyn ProjectHandle, args: &Map<String, Value>) -> ToolResult {
    let vcs = vcs_fake::Repository::default();
    let root = project.root();
    vcs.make_repository(root).unwrap();
    vcs.commit_index(root, "a", "a@b", "initial").unwrap();
    handle_orphans(project, args, &vcs, &FakeStore::default(), &|_| Box::new(FakeIo::default()))
}

fn answer(args: Value) -> ToolResult {
    fixture_answer(&FakeProject::new("/fixture"), args.as_object().unwrap())
}

#[test]
fn a_missing_base_answers_the_required_guidance() {
    let result = answer(json!({}));
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, "✗ base is required: the git ref to compare against, e.g. \"origin/main\". Orphans lists the symbols added since the merge base of base and HEAD.");
}

#[test]
fn a_non_string_format_answers_the_format_guidance() {
    let result = answer(json!({"base": "HEAD", "format": 3}));
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, "✗ format must be text or json.");
}

#[test]
fn an_unknown_base_answers_guidance_not_an_error() {
    let result = answer(json!({"base": "no-such-ref"}));
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, "✗ base ref \"no-such-ref\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`.");
}

#[test]
fn a_known_base_answers_the_report() {
    let result = answer(json!({"base": "HEAD"}));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.lines().next().unwrap().starts_with("orphans — "), "{text}");
    assert!(text.contains("added symbols: 0"), "{text}");
}
