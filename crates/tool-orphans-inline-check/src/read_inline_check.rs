//! `read_inline_check`: C3's answer for one found symbol, read in one state of the index (server spec rules 57 and
//! 64).
//!
//! It reads the index and files on disk, so it has no unit test: crates/tessera/tests/tools/xiu_inline_check.rs
//! (`zit_xiu_inline_check_non_function`, `zit_xiu_inline_check_unsupported_language`,
//! `zit_xiu_inline_check_python_false` and the rest) proves it.

use super::facts_answer::facts_answer;
use ::extract::{inline_facts, FunctionPosition, InlineFactsAnswer};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::shared::{Language, Node, NodeKind};
use ::tool_support::completeness::used_records;
use ::tool_support::handlers::xiu::{bytes_hash, file_stale, SymbolId};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};

/// Rule 64's answer for `target`. A symbol that is not a function or method answers `{"id", "unsupported"}` in
/// plain words (rule 64). A function or method in a language other than Rust or Python answers only
/// `{"unsupported": "not supported for <language> yet"}`, with no id (rule 57). A target whose own file is still
/// stale on disk (`file_stale`) answers `{"id", "file", "hash", "stale": true}` with the disk bytes' `bytes_hash` and
/// nothing more (rule 36). Otherwise its file's disk content gives `inline_facts` at the target's start: a function
/// or method with facts, a body-less one included, answers `facts_answer` (with its call sites and completeness),
/// `NoFunction` (no function or method starts at the target's line) answers `{"id", "unsupported"}`, and
/// `Unsupported` answers the language answer. The `unsupported` and stale answers carry no completeness of their
/// own, since they list no call sites; `used` holds the target file's record. A file that cannot be read is the
/// `tool_failure` answer.
pub(super) fn read_inline_check(project: &IndexedProject, target: &Node) -> OneStateAnswer {
    let id = SymbolId { file: target.file_path.clone(), qualified_name: target.qualified_name.clone() }.to_string();
    if !matches!(target.kind, NodeKind::Function | NodeKind::Method) {
        let words = format!("{} is a {}, not a function or method.", target.name, target.kind.as_str());
        return plain(project, target, json!({"id": id, "unsupported": words}));
    }
    if !matches!(target.language, Language::Rust | Language::Python) {
        return plain(project, target, unsupported_language(target.language));
    }
    let file = target.file_path.as_str();
    let Some(path) = path_within_root(project.root(), file) else {
        return OneStateAnswer::Failed(tool_failure(&format!("{file} is not under the project root")));
    };
    if file_stale(project, file, &path) {
        let hash = std::fs::read(&path).ok().map(|bytes| bytes_hash(&bytes));
        return plain(project, target, json!({"id": id, "file": file, "hash": hash, "stale": true}));
    }
    let content = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&format!("cannot read {file}: {error}"))),
    };
    let start = FunctionPosition { start_line: target.start_line, start_column: target.start_column };
    match inline_facts(&content, target.language, start) {
        InlineFactsAnswer::Facts { reasons, body } => facts_answer(project, target, &id, &reasons, body),
        InlineFactsAnswer::NoFunction => {
            let words = format!("no function or method of {} starts at line {}.", target.name, target.start_line);
            plain(project, target, json!({"id": id, "unsupported": words}))
        }
        InlineFactsAnswer::Unsupported => plain(project, target, unsupported_language(target.language)),
    }
}

/// Rule 57's answer for a language inline-check does not read, with Tessera's name for it; the rule's answer has
/// no id.
fn unsupported_language(language: Language) -> Value {
    json!({"unsupported": format!("not supported for {} yet", language.as_str())})
}

/// `body` as an answer with no completeness of its own, which used the target's own file.
fn plain(project: &IndexedProject, target: &Node, body: Value) -> OneStateAnswer {
    OneStateAnswer::Answer {
        body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used: used_records(project, [target.file_path.as_str()]),
    }
}
