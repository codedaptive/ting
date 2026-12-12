use super::explore_parts_answer::answer;
use super::explore_parts_read::read_explore;
use super::explore_parts_settled::settled;
use super::rendering::ExploreAnswer;
use crate::explore::session::ExploreEmission;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::FileRecord;
use ::store::StateRead;
use ::tool_support::handlers::xiu::catch_up;
use ::tool_support::handlers::xiu::RevisionMove;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;
use serde_json::Map;
use std::cell::RefCell;
use serde_json::Value;

pub(super) type ExploreRead = (
    StateRead<Result<(ExploreAnswer, Vec<FileRecord>, bool), String>>,
    Vec<String>,
    Option<RevisionMove>,
    usize,
);

pub(super) enum Settled {
    Explore(ExploreRead),
    Guidance(StateRead<OneStateAnswer>, Option<RevisionMove>, usize),
}

pub(crate) fn explore_parts(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
    fresh_sync: Option<&dyn FreshSync>,
    files: &RefCell<Vec<String>>,
) -> (ToolResult, Option<ExploreEmission>) {
    let read = || settled(project, read_explore(project, query, args, prior, node_listed));
    let first = match read() {
        Ok(first) => first,
        Err(done) => return done,
    };
    let behind = match &first {
        Settled::Explore((_, stale, moved, _)) => !stale.is_empty() || moved.is_some(),
        Settled::Guidance(_, moved, _) => moved.is_some(),
    };
    let Some(fresh_sync) = fresh_sync.filter(|_| behind) else {
        return answer(project.root(), first, files);
    };
    catch_up(project, fresh_sync);
    match read() {
        Ok(second) => answer(project.root(), second, files),
        Err(done) => done,
    }
}
