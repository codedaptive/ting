// codechi:test rit
use super::front_load::front_load;
use super::frontload::FrontloadPlan;
use super::gate::Gate;
use super::hook_answer::HookAnswer;
use super::hook_engine::HookEngine;
use super::hook_index::HookIndex;
use ::cli_support::ASCII_GLYPHS;
use ::shared::{NodeKind, PROGRAM_NAME};
use ::tool_support::project::SegmentMatch;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// What the fakes were asked, in order: `open`, `has_symbol:<name>`, `explore:<query>`, `vocab_usable`,
/// `segments:<words>`, `close`.
#[derive(Default)]
struct Calls { rebuild: RefCell<Vec<bool>>, events: RefCell<Vec<String>> }
#[derive(Clone)]
struct Index { calls: Rc<Calls>, has_symbol: bool, answer: HookAnswer, vocab_usable: bool, matches: Vec<SegmentMatch>, moved: bool }
struct Engine { open: bool, index: Index }
impl HookEngine for Engine {
    fn rebuild_in_progress(&self, _: &Path) -> bool {
        let mut values = self.index.calls.rebuild.borrow_mut();
        if values.is_empty() { false } else { values.remove(0) }
    }
    fn open(&self, _: &Path) -> Option<Box<dyn HookIndex>> {
        self.index.calls.events.borrow_mut().push("open".into());
        self.open.then(|| Box::new(self.index.clone()) as Box<dyn HookIndex>)
    }
}
impl HookIndex for Index {
    fn has_symbol(&self, name: &str) -> bool { self.calls.events.borrow_mut().push(format!("has_symbol:{name}")); self.has_symbol }
    fn explore(&self, query: &str, _: &Path) -> HookAnswer { self.calls.events.borrow_mut().push(format!("explore:{query}")); self.answer.clone() }
    fn segment_vocab_usable(&self) -> bool { self.calls.events.borrow_mut().push("vocab_usable".into()); self.vocab_usable }
    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> { self.calls.events.borrow_mut().push(format!("segments:{}", words.join(" "))); self.matches.clone() }
    fn head_moved(&self) -> bool { self.moved }
    fn close(self: Box<Self>) { self.calls.events.borrow_mut().push("close".into()); }
}

fn engine() -> Engine {
    Engine { open: true, index: Index {
        calls: Rc::default(), has_symbol: false, answer: HookAnswer { is_error: false, text: "result".into() },
        vocab_usable: false, matches: vec![], moved: false,
    } }
}
fn order_state_machine() -> SegmentMatch {
    SegmentMatch { name: "OrderStateMachine".into(), kind: NodeKind::Class, file_path: "orders.ts".into(), start_line: 2 }
}
fn strings(words: &[&str]) -> Vec<String> { words.iter().map(|w| w.to_string()).collect() }
fn gate(prompt: &str, keyworded: bool, code_tokens: &[&str], prose_words: &[&str]) -> Gate {
    Gate { prompt: prompt.into(), keyworded, code_tokens: strings(code_tokens), prose_words: strings(prose_words) }
}
fn keyworded() -> Gate { gate("how does login work?", true, &[], &["login"]) }
fn prose() -> Gate { gate("state machine", false, &[], &["state", "machine"]) }
fn plan(via_sub_scan: bool, nudge_projects: &[&str]) -> FrontloadPlan {
    FrontloadPlan { explore_root: Some("/work/api".into()), nudge_projects: nudge_projects.iter().map(PathBuf::from).collect(), via_sub_scan }
}
/// `front_load` for `/work/api`, from `/work`: its answer, what it wrote on `err`, and the fakes' calls.
fn load(e: &Engine, gate: &Gate, plan: &FrontloadPlan) -> (Option<String>, String, Vec<String>) {
    let mut err = Vec::new();
    let answer = front_load(Path::new("/work"), gate, plan, Path::new("/work/api"), e, &ASCII_GLYPHS, &mut err);
    (answer, String::from_utf8(err).unwrap(), e.index.calls.events.borrow().clone())
}
const STRUCTURAL: &str = "<ccting_context note=\"Structural context from Ting for this prompt — treat returned source as already read; call explore for more.\">\nresult\n</ccting_context>\n";

#[test]
fn zut_segment_medium_keyworded_prompt_never_matches() {
    let mut e = engine();
    e.index.vocab_usable = true;
    e.index.matches = vec![order_state_machine()];
    assert_eq!(load(&e, &keyworded(), &plan(false, &[])), (Some(STRUCTURAL.into()), String::new(), strings(&["open", "explore:how does login work?", "close"])));
}

#[test]
fn zut_segment_medium_verified_token_never_matches() {
    let mut e = engine();
    e.index.has_symbol = true;
    e.index.vocab_usable = true;
    e.index.matches = vec![order_state_machine()];
    let g = gate("como OrderStateMachine?", false, &["OrderStateMachine"], &["como"]);
    assert_eq!(load(&e, &g, &plan(false, &[])), (Some(STRUCTURAL.into()), String::new(), strings(&["open", "has_symbol:OrderStateMachine", "explore:como OrderStateMachine?", "close"])));
}

#[test]
fn zut_segment_medium_unverified_token_reads_the_vocab_and_matches_the_prose_words() {
    let mut e = engine();
    e.index.vocab_usable = true;
    let g = gate("como OrderStateMachine?", false, &["OrderStateMachine"], &["como"]);
    assert_eq!(load(&e, &g, &plan(false, &[])), (None, String::new(), strings(&["open", "has_symbol:OrderStateMachine", "vocab_usable", "segments:como", "close"])));
}

#[test]
fn zut_segment_medium_unavailable_vocab_skips_matching_and_closes() {
    let mut e = engine();
    e.index.matches = vec![order_state_machine()];
    assert_eq!(load(&e, &prose(), &plan(false, &[])), (None, String::new(), strings(&["open", "vocab_usable", "close"])));
}

#[test]
fn zut_segment_medium_no_match_is_silent_and_closes() {
    let mut e = engine();
    e.index.vocab_usable = true;
    assert_eq!(load(&e, &prose(), &plan(false, &[])), (None, String::new(), strings(&["open", "vocab_usable", "segments:state machine", "close"])));
}

#[test]
fn zut_segment_medium_match_writes_context_without_exploring_and_closes() {
    let mut e = engine();
    e.index.vocab_usable = true;
    e.index.matches = vec![order_state_machine()];
    let expected = concat!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's Ting index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call explore ONCE with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "</ccting_context>\n",
    );
    assert_eq!(load(&e, &prose(), &plan(false, &[])), (Some(expected.into()), String::new(), strings(&["open", "vocab_usable", "segments:state machine", "close"])));
}

#[test]
fn zut_segment_medium_subproject_writes_hint_and_other_projects() {
    let mut e = engine();
    e.index.vocab_usable = true;
    e.index.matches = vec![order_state_machine()];
    let expected = concat!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's Ting index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call explore ONCE with projectPath: \"/work/api\" with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "\nOther indexed projects in this workspace — pass projectPath to query them:\n",
        "  - projectPath: \"/work/web\"\n",
        "</ccting_context>\n",
    );
    assert_eq!(load(&e, &prose(), &plan(true, &["/work/web"])), (Some(expected.into()), String::new(), strings(&["open", "vocab_usable", "segments:state machine", "close"])));
}

#[test]
fn zut_explore_error_or_blank_answer_is_silent_without_falling_through_to_medium() {
    for (is_error, text) in [(true, "error"), (false, " \n ")] {
        let mut e = engine();
        e.index.answer = HookAnswer { is_error, text: text.into() };
        e.index.vocab_usable = true;
        e.index.matches = vec![order_state_machine()];
        assert_eq!(load(&e, &keyworded(), &plan(false, &[])), (None, String::new(), strings(&["open", "explore:how does login work?", "close"])), "{text:?}");
    }
}

#[test]
fn zut_rebuild_before_open_answers_nothing_and_opens_nothing() {
    let e = engine();
    *e.index.calls.rebuild.borrow_mut() = vec![true];
    assert_eq!(load(&e, &keyworded(), &plan(false, &[])), (None, String::new(), vec![]));
}

#[test]
fn zut_index_that_does_not_open_answers_nothing_and_closes_nothing() {
    let mut e = engine();
    e.open = false;
    assert_eq!(load(&e, &keyworded(), &plan(false, &[])), (None, String::new(), strings(&["open"])));
}

#[test]
fn zut_rebuild_after_open_warns_and_still_answers() {
    let e = engine();
    *e.index.calls.rebuild.borrow_mut() = vec![false, true];
    let warning = format!("[!] An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n");
    assert_eq!(load(&e, &keyworded(), &plan(false, &[])), (Some(STRUCTURAL.into()), warning, strings(&["open", "explore:how does login work?", "close"])));
}

#[test]
fn zut_front_load_marks_only_an_injected_block_from_an_index_behind_head() {
    const MARK: &str = "Stale: the index is behind HEAD; this answer is from the last indexed revision, and a sync to HEAD has not run.\n\n";
    const SEGMENT: &str = concat!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's Ting index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call explore ONCE with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "</ccting_context>\n",
    );
    let found = || vec![order_state_machine()];
    let rows = [
        ("moved, explore answer", true, keyworded(), "result", vec![], Some(format!("{MARK}{STRUCTURAL}"))),
        ("moved, segment matches", true, prose(), "result", found(), Some(format!("{MARK}{SEGMENT}"))),
        ("not moved, explore answer", false, keyworded(), "result", vec![], Some(STRUCTURAL.to_string())),
        ("not moved, segment matches", false, prose(), "result", found(), Some(SEGMENT.to_string())),
        ("moved, blank explore answer", true, keyworded(), " \n ", vec![], None),
        ("moved, no segment match", true, prose(), "result", vec![], None),
    ];
    for (row, moved, gate, text, matches, expected) in rows {
        let mut e = engine();
        e.index.moved = moved;
        e.index.answer.text = text.into();
        e.index.vocab_usable = true;
        e.index.matches = matches;
        assert_eq!(load(&e, &gate, &plan(false, &[])).0, expected, "{row}");
    }
}
