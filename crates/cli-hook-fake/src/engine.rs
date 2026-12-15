use cli_hook_api::{HookAnswer, HookEngine, HookIndex};
use search_api::SegmentMatch;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Events observed before and after the hook releases an index.
#[derive(Default)]
pub struct State {
    pub rebuild: RefCell<Vec<bool>>,
    pub opens: Cell<usize>,
    pub closes: Cell<usize>,
    pub names: RefCell<Vec<String>>,
    pub queries: RefCell<Vec<String>>,
    pub vocab_usable: Cell<bool>,
    pub events: RefCell<Vec<&'static str>>,
    pub matches: RefCell<Vec<SegmentMatch>>,
    pub segment_words: RefCell<Vec<Vec<String>>>,
}

/// The project roots and declarations available to the hook.
#[derive(Default, Clone)]
pub struct Engine {
    pub state: Rc<State>,
    pub roots: Vec<PathBuf>,
    pub open: bool,
    pub verified: bool,
    pub panic_on_read: bool,
    pub error: bool,
    pub text: String,
}

impl HookEngine<SegmentMatch> for Engine {
    fn rebuild_in_progress(&self, root: &Path) -> bool {
        assert!(!self.panic_on_read, "engine failure");
        if !self.roots.is_empty() && !self.roots.iter().any(|p| p == root) { return false; }
        let mut values = self.state.rebuild.borrow_mut();
        if values.is_empty() { false } else { values.remove(0) }
    }

    fn open(&self, root: &Path) -> Option<Box<dyn HookIndex<SegmentMatch>>> {
        self.state.opens.set(self.state.opens.get() + 1);
        if !self.open || !self.roots.is_empty() && !self.roots.iter().any(|p| p == root) {
            return None;
        }
        Some(Box::new(self.clone()))
    }
}

impl HookIndex<SegmentMatch> for Engine {
    fn has_symbol(&self, name: &str) -> bool {
        self.state.names.borrow_mut().push(name.into());
        self.verified && name == "OrderStateMachine" || self.state.matches.borrow().iter().any(|m| m.name == name)
    }

    fn explore(&self, query: &str, _: &Path) -> HookAnswer {
        self.state.queries.borrow_mut().push(query.into());
        let text = self.text.replace("{query}", query);
        HookAnswer { is_error: self.error, text }
    }

    fn segment_vocab_usable(&self) -> bool {
        self.state.events.borrow_mut().push("vocab_usable");
        self.state.vocab_usable.get() || !self.state.matches.borrow().is_empty()
    }

    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> {
        self.state.segment_words.borrow_mut().push(words.to_vec());
        self.state.matches.borrow().iter().filter(|m| {
            let name = m.name.to_lowercase();
            words.iter().filter(|w| name.contains(&w.to_lowercase())).count() >= 2
        }).take(6).cloned().collect()
    }

    fn close(self: Box<Self>) {
        self.state.events.borrow_mut().push("close");
        self.state.closes.set(self.state.closes.get() + 1);
    }
}
