//! `search_parts`: the parts of a `search` answer, read in one state of the index.
//! No sibling test: it reads a real store. The search rows of crates/ccting/tests/tools/tool_index_state_all.rs and
//! `handle_search_tests.rs` prove it.

use serde_json::{Map, Value};

use ::tool_support::completeness::used_records;
use ::tool_support::handlers::clamped_number;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::handlers::focus::nothing_in_focus_text;
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

use super::format_search_results::format_search_results;
use super::scoped_search_hits;

/// The fork's `handleSearch` answer for `query`, as `handle_search` runs it inside one state: `limit` defaults to 10,
/// held to 1..=100; fractions survive focus overfetch, integer slicing follows. `kind` and focus filter hits;
/// `scope: "repo"` lifts focus. The hits are the `body`, which may be cut. With no hit, the `tail` is the sentence:
/// how to widen when hits exist only outside the focus, else the plain not-found sentence. A read failure is `Failed`
/// (`tool_failure`). The answer has no completeness line of its own; its used files are the files of the hits in the
/// answer (`used_records`).
pub(crate) fn search_parts(project: &IndexedProject, args: &Map<String, Value>, query: &str) -> OneStateAnswer {
    let limit = clamped_number(args, "limit", 10.0, 1.0, 100.0);
    let kind = args.get("kind").and_then(Value::as_str);
    let prefixes = focus_prefixes_of_call(project, args, true);
    let (hits, found) = match scoped_search_hits(project, query, kind, limit, prefixes.as_deref()) {
        Ok(hits) => hits,
        Err(err) => return OneStateAnswer::Failed(tool_failure(&err)),
    };
    let used = used_records(project, hits.iter().map(|hit| hit.node.file_path.as_str()));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    let (body, tail) = match (hits.is_empty(), found, prefixes.as_deref()) {
        (false, ..) => (format_search_results(&hits), String::new()),
        (true, true, Some(prefixes)) => (String::new(), nothing_in_focus_text(args, prefixes)),
        (true, ..) => (String::new(), format!("No results found for \"{query}\"")),
    };
    OneStateAnswer::Answer { body, tail, completeness: None, used }
}
