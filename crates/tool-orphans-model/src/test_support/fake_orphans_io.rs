use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use crate::{OrphansIo, SearchHits};
use tool_support::queries_shared::ChangedFile;

#[derive(Default)]
pub struct FakeIo {
    pub pre_images: HashMap<String, String>,
    pub sources: HashMap<String, String>,
    pub answers: RefCell<VecDeque<Result<SearchHits, String>>>,
    pub calls: RefCell<Vec<(String, usize)>>,
}

impl OrphansIo for FakeIo {
    fn pre_image(&self, file: &ChangedFile) -> Option<String> {
        self.pre_images.get(&file.path).cloned()
    }
    fn source(&self, path: &str) -> Option<String> {
        self.sources.get(path).cloned()
    }
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        self.calls.borrow_mut().push((pattern.to_owned(), max_hits));
        self.answers.borrow_mut().pop_front().unwrap_or_else(|| Ok(SearchHits::default()))
    }
}
