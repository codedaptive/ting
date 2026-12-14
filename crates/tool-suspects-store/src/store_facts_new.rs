//! `StoreFacts::new`: facts over one store and one project, with no error kept yet.

use super::StoreFacts;
use resolve_base_model::context::ResolutionContext;
use std::cell::RefCell;
use graph_api::NodeReads;

impl<'a> StoreFacts<'a> {
    pub fn new(reads: &'a dyn NodeReads, context: &'a dyn ResolutionContext) -> Self {
        StoreFacts { reads, context, error: RefCell::new(None) }
    }
}
