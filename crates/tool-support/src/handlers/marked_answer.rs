use ::server_core::projects::ProjectHandle;
use ::shared::FileRecord;
use serde_json::Value;

use super::one_state_answer::OneStateAnswer;
use super::xiu::marked_stale;
use crate::completeness::{stale_files_with, Completeness};
use crate::project::IndexedProject;

pub(crate) fn marked_answer(
    project: &IndexedProject,
    value: &Value,
    used: Vec<FileRecord>,
) -> (OneStateAnswer, Vec<String>) {
    let marked = marked_stale(value);
    (
        OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(value).unwrap_or_default(),
            tail: String::new(),
            completeness: (!marked.is_empty() || !stale_files_with(project.file_source(), project.root(), &used).is_empty())
                .then(Completeness::default),
            used,
        },
        marked,
    )
}
