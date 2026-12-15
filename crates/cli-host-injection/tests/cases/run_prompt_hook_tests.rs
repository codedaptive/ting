use cli_hook_fake::{Engine, Probes};
use cli_host_injection::run_prompt_hook;
use cli_support_terminal::ASCII_GLYPHS;
use shared::PROGRAM_NAME;
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};

fn setup() -> (Probes, Engine) {
    let mut probes = Probes::default();
    probes.initialized.insert("/work".into());
    probes.workspaces.insert("/work".into());
    (probes, Engine { text: "result".into(), open: true, ..Default::default() })
}
fn run(raw: &str, probes: &Probes, engine: &Engine) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_prompt_hook(Path::new("/work"), &mut Cursor::new(raw), None, probes, engine, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
fn high(body: &str, more: &str, others: &str) -> String {
    format!("<ccting_context note=\"Structural context from Ting for this prompt — treat returned source as already read; {more}.\">\n{body}{others}\n</ccting_context>\n")
}

#[test]
fn zut_subproject_high_includes_project_hint_and_other_projects() {
    let (mut p, e) = setup();
    p.initialized.clear();
    p.subs = vec!["/work/api".into(), "/work/web".into()];
    assert_eq!(run(r#"{"prompt":"how does api work?"}"#, &p, &e), (0, high("result", "call explore with projectPath: \"/work/api\" for more", "\nOther indexed projects in this workspace — pass projectPath to query them:\n  - projectPath: \"/work/web\"\n"), String::new()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_single_subproject_high_has_hint_without_others() {
    let (mut p, e) = setup(); p.initialized.clear(); p.subs = vec!["/work/api".into()];
    assert_eq!(run(r#"{"prompt":"how does it work?"}"#, &p, &e), (0, high("result", "call explore with projectPath: \"/work/api\" for more", ""), String::new()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_ambiguous_workspace_outputs_nudge_only() {
    let (mut p, e) = setup(); p.initialized.clear(); p.subs = vec!["/work/api".into(), "/work/web".into()];
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e), (0, "<ccting_context note=\"Ting is available for this workspace's indexed sub-projects — query one by passing projectPath to explore.\">\nThis workspace's Ting indexes live in sub-projects. To use Ting, call explore with the projectPath of the relevant one:\n  - projectPath: \"/work/api\"\n  - projectPath: \"/work/web\"\n</ccting_context>\n".into(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_verified_token_explores_unverified_token_is_silent_and_both_close() {
    for verified in [false, true] {
        let (p, mut e) = setup(); e.verified = verified;
        let result = run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e);
        assert_eq!(result, (0, if verified { high("result", "call explore for more", "") } else { String::new() }, String::new()));
        assert!(!e.state.names.borrow().is_empty());
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[path = "hook_exploration.rs"]
mod hook_exploration;
#[path = "hook_input.rs"]
mod hook_input;
