//! `ts_class_lines`: a TS/JS class's source lines with their comments removed.

use resolve_type_memo::TsFieldMemo;

/// How many class ranges' lines `class_lines` keeps (fork `TS_CLASS_LINES_KEEP`, `name-matcher.ts:30099`, which
/// counts classes): a minified file's class can be its whole text, so only the latest are kept.
const TS_CLASS_LINES_KEEP: usize = 32;
use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use std::sync::{Arc, LazyLock, PoisonError};

// Fork `name-matcher.ts:30115`: `//.*$` then `/\*.*?\*/` (global). JavaScript's `.` stops at `\r`, U+2028 and U+2029
// (Rust's stops only at `\n`, which a split line never holds), so those are written out; a compile error removes
// nothing.
static LINE_COMMENT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new("//[^\r\u{2028}\u{2029}]*$"));
static BLOCK_COMMENT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new("/\\*[^\r\u{2028}\u{2029}]*?\\*/"));

/// The lines `start_line..=end_line` of `cls`'s file, split at `\n` and kept with any `\r`, each with a `//` comment
/// to the line's end, then every `/* ... */` closed on the line, removed (fork `tsClassDecl`, `name-matcher.ts:
/// 30101-30123`). Empty when the file cannot be read. The lines are kept in `memo` by file and range, the latest
/// `TS_CLASS_LINES_KEEP` ranges (fork :30097-30125, which keys them by class), so two classes on the same range, as
/// in a one-line minified file, read them once. The crate's other class-body readers do not fit:
/// `receiver_type`'s `class_member_lines` drops lines below the class's top level and blanks strings,
/// `class_member_type` reads Java-style `Type name`, and `is_collapsed_self_recursion` keeps its own reader.
pub(crate) fn ts_class_lines(cls: &Node, ctx: &dyn ResolutionContext, memo: &TsFieldMemo) -> Arc<[String]> {
    let key = (cls.file_path.clone(), cls.start_line, cls.end_line);
    let kept = memo.class_lines.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, hit)) = kept.iter().find(|(k, _)| *k == key) {
        return hit.clone();
    }
    drop(kept);
    let lines: Arc<[String]> = stripped_lines(cls, ctx).into();
    let mut kept = memo.class_lines.lock().unwrap_or_else(PoisonError::into_inner);
    if kept.len() >= TS_CLASS_LINES_KEEP {
        kept.pop_front();
    }
    kept.push_back((key, lines.clone()));
    lines
}

/// `ts_class_lines`'s lines, read and stripped.
fn stripped_lines(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let Some(source) = ctx.read_file(&cls.file_path) else {
        return Vec::new();
    };
    let first = usize::try_from(cls.start_line).unwrap_or(0).saturating_sub(1);
    let last = usize::try_from(cls.end_line).unwrap_or(0);
    source
        .split('\n')
        .take(last)
        .skip(first)
        .map(|line| {
            let line = LINE_COMMENT.as_ref().map_or(line.into(), |re| re.replace(line, ""));
            BLOCK_COMMENT.as_ref().map_or(line.to_string(), |re| re.replace_all(&line, "").into_owned())
        })
        .collect()
}
