//! `answer_missing`: C2's answer for a path inside the project root that is not on disk (server spec rules 35, 54, 57
//! and 63).

use super::imports_json;
use crate::xiu_module_path::{in_one_state, unsupported};
use ::tool_protocol::ProjectHandle;
use ::tool_protocol::{FreshSync, ToolResult};
use shared_model::Language;
use tool_support_state::{stale_files, used_records};
use tool_support_completeness::Completeness;
use tool_support_revision::catch_up;
use tool_support_xiu::{indexes_path, NOT_INDEXED};
use tool_support_answers::{answer_json_in_one_state, OneStateAnswer};

/// Answers `rel`, an index key inside the root with no bytes on disk, with a null hash and no imports. A path the
/// index still holds a record for is never answered `not_indexed`, whatever the ignore rules now say (rule 35 is only
/// for a file the index does not hold). A path it does not hold that Tessera does not index (`indexes_path`) answers
/// `not_indexed`, never stale (rule 35). A path whose language, from its name, is other than Rust or Python answers
/// `unsupported` (rule
/// 57). Otherwise, when the index holds a record for it and `fresh_sync` is lent, the root is caught up once. The
/// record that sets `stale` is looked up in the one state of the index the answer is given in (rule 54), as the
/// answer's used file, so a record that outlasts the catch-up gives completeness `stale` and `staleFiles` (rules 53
/// and 57); the checks that decide `not_indexed` and the catch-up read it before that state. `is_stale` is not asked
/// for `stale`: with no bytes on disk there is nothing to hash, so the held record decides.
pub(super) fn answer_missing(project: &dyn ProjectHandle, rel: &str, fresh_sync: Option<&dyn FreshSync>) -> ToolResult {
    let root = project.root();
    let held = project.graph().file_by_path(rel).ok().flatten().is_some();
    if !held && !indexes_path(root, rel) {
        return in_one_state(project, imports_json(rel, None, false, Some(NOT_INDEXED), &[]));
    }
    let language = project.sources().detect_language(root, rel, None, None);
    if !matches!(language, Language::Rust | Language::Python) {
        return unsupported(project, language.as_str());
    }
    if let (true, Some(fresh_sync)) = (held, fresh_sync) {
        catch_up(project, fresh_sync);
    }
    answer_json_in_one_state(project, |project| {
        let used = used_records(project, [rel]);
        OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&imports_json(rel, None, !used.is_empty(), None, &[]))
                .unwrap_or_default(),
            tail: String::new(),
            completeness: (!stale_files(project.root(), &used).is_empty()).then(Completeness::default),
            used,
        }
    })
}
