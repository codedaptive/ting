use cli_host_frontload::FrontloadProbes;
use cli_host_injection::HookAnswer;
use cli_host_injection::HookEngine;
use cli_host_injection::HookIndex;
use cli_host_injection::run_prompt_hook;
use cli_support::ASCII_GLYPHS;
use shared::PROGRAM_NAME;
use std::cell::{Cell, RefCell};
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use ::tool_support::project::SegmentMatch;

struct Probes { initialized: Vec<PathBuf>, subs: Vec<PathBuf>, asked: RefCell<Vec<PathBuf>> }
impl FrontloadProbes for Probes {
    fn is_initialized(&self, dir: &Path) -> bool { self.asked.borrow_mut().push(dir.into()); self.initialized.iter().any(|p| p == dir) }
    fn looks_like_project_root(&self, _: &Path) -> bool { !self.subs.is_empty() }
    fn find_indexed_subproject_roots(&self, _: &Path) -> Vec<PathBuf> { self.subs.clone() }
}
#[derive(Default)]
struct State { rebuild: RefCell<Vec<bool>>, opens: Cell<usize>, closes: Cell<usize>, names: RefCell<Vec<String>>, queries: RefCell<Vec<String>>, vocab_usable: Cell<bool>, events: RefCell<Vec<&'static str>>, matches: RefCell<Vec<SegmentMatch>>, segment_words: RefCell<Vec<Vec<String>>> }
struct Engine { state: Rc<State>, open: bool, verified: bool, error: bool, text: String }
struct Index { state: Rc<State>, verified: bool, error: bool, text: String }
impl HookEngine for Engine {
    fn rebuild_in_progress(&self, _: &Path) -> bool {
        let mut values = self.state.rebuild.borrow_mut();
        if values.is_empty() { false } else { values.remove(0) }
    }
    fn open(&self, _: &Path) -> Option<Box<dyn HookIndex>> {
        self.state.opens.set(self.state.opens.get() + 1);
        if !self.open { return None; }
        Some(Box::new(Index { state: self.state.clone(), verified: self.verified, error: self.error, text: self.text.clone() }))
    }
}
impl HookIndex for Index {
    fn has_symbol(&self, name: &str) -> bool { self.state.names.borrow_mut().push(name.into()); self.verified }
    fn explore(&self, query: &str, _: &Path) -> HookAnswer {
        self.state.queries.borrow_mut().push(query.into());
        HookAnswer { is_error: self.error, text: self.text.clone() }
    }
    fn segment_vocab_usable(&self) -> bool { self.state.events.borrow_mut().push("vocab_usable"); self.state.vocab_usable.get() }
    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> {
        self.state.segment_words.borrow_mut().push(words.to_vec());
        self.state.matches.borrow().iter().map(|m| SegmentMatch {
            name: m.name.clone(), kind: m.kind, file_path: m.file_path.clone(), start_line: m.start_line,
        }).collect()
    }
    fn close(self: Box<Self>) { self.state.events.borrow_mut().push("close"); self.state.closes.set(self.state.closes.get() + 1); }
}
fn setup() -> (Probes, Engine) {
    (Probes { initialized: vec![PathBuf::from("/work")], subs: vec![], asked: RefCell::default() }, Engine {
        state: Rc::new(State::default()), open: true, verified: false, error: false, text: "result".into(),
    })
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
