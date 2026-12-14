use std::cell::RefCell;
use std::collections::HashMap;
use tool_orphans_model::{OrphansIo, SearchHits, TextHit};

/// Working text and merge-base text are independent of the indexed search corpus.
#[derive(Clone, Default)]
pub struct FakeIo {
    pub pre_images: HashMap<String, String>,
    pub sources: HashMap<String, String>,
    pub indexed: Vec<TextHit>,
    pub unread: usize,
    pub capacity: Option<usize>,
    pub failure: Option<String>,
    pub calls: RefCell<Vec<(String, usize)>>,
}

impl OrphansIo for FakeIo {
    fn pre_image(&self, path: &str) -> Option<String> {
        self.pre_images.get(path).cloned()
    }

    fn source(&self, path: &str) -> Option<String> {
        self.sources.get(path).cloned()
    }

    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        self.calls.borrow_mut().push((pattern.to_owned(), max_hits));
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let pattern = regex::Regex::new(pattern).map_err(|error| error.to_string())?;
        let limit = self.capacity.unwrap_or(max_hits).min(max_hits);
        let mut matching = self.indexed.iter().filter(|line| pattern.is_match(&line.text));
        let hits = matching.by_ref().take(limit).cloned().collect();
        Ok(SearchHits { hits, truncated: matching.next().is_some(), unread: self.unread })
    }
}
