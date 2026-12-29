use super::facts_answer::facts_answer;
use ::extract::{inline_facts, FunctionPosition, InlineFactsAnswer};
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::{FileSource, FileSourceError, Language, Node, NodeKind};
use ::tool_support::completeness::used_records;
use ::tool_support::folder::{sparse_top_of, SparseTop};
use ::tool_support::handlers::xiu::{bytes_hash, file_stale, path_read, PathRead, SymbolId};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn read_inline_check(project: &IndexedProject, target: &Node) -> OneStateAnswer {
    let id = SymbolId { file: target.file_path.clone(), qualified_name: target.qualified_name.clone() }.to_string();
    if !matches!(target.kind, NodeKind::Function | NodeKind::Method) {
        let words = format!("{} is a {}, not a function or method.", target.name, target.kind.as_str());
        return plain(project, target, json!({"id": id, "unsupported": words}));
    }
    if !matches!(target.language, Language::Rust | Language::Python) {
        return plain(project, target, unsupported_language(target.language));
    }
    let top = sparse_top_of(&default_vcs(), project.root());
    let content = match target_content(project, &top, target, &id) {
        Ok(content) => content,
        Err(answer) => return answer,
    };
    let start = FunctionPosition { start_line: target.start_line, start_column: target.start_column };
    match inline_facts(&content, target.language, start) {
        InlineFactsAnswer::Facts { reasons, body } => facts_answer(project, &top, target, &id, &reasons, body),
        InlineFactsAnswer::NoFunction => {
            let words = format!("no function or method of {} starts at line {}.", target.name, target.start_line);
            plain(project, target, json!({"id": id, "unsupported": words}))
        }
        InlineFactsAnswer::Unsupported => plain(project, target, unsupported_language(target.language)),
    }
}

fn target_content(
    project: &IndexedProject,
    top: &SparseTop,
    target: &Node,
    id: &str,
) -> Result<String, OneStateAnswer> {
    let file = target.file_path.as_str();
    let content = match path_read(project, top, file) {
        PathRead::Folder => {
            let files = project.file_source();
            let Some(path) = path_within_root_in(files, project.root(), file) else {
                return Err(OneStateAnswer::Failed(tool_failure(&format!("{file} is not under the project root"))));
            };
            if file_stale(project, top, file, &path) {
                let hash =
                    files.read_file(&path, u64::MAX).ok().and_then(|read| read.bytes).map(|bytes| bytes_hash(&bytes));
                return Err(plain(project, target, json!({"id": id, "file": file, "hash": hash, "stale": true})));
            }
            inline_content(files, &path)
        }
        PathRead::View(Some(bytes)) => String::from_utf8(bytes).map_err(|error| error.to_string()),
        PathRead::View(None) => Err("not in the committed view".into()),
        PathRead::Unread(kind) => {
            let body = json!({"id": id, "file": file, "hash": null, "not_indexed": kind.reason()});
            return Err(plain(project, target, body));
        }
    };
    content.map_err(|error| OneStateAnswer::Failed(tool_failure(&format!("cannot read {file}: {error}"))))
}

fn inline_content(files: &dyn FileSource, path: &Path) -> Result<String, String> {
    let read = files.read_file(path, u64::MAX).map_err(|error| match error {
        FileSourceError::Io(message) => message,
        other => format!("{other:?}"),
    })?;
    String::from_utf8(read.bytes.ok_or("not read whole")?).map_err(|error| error.to_string())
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
