//! `class_member_lines_shared`: the lines of a class body that declare its members, remembered for
//! the current resolver run.

use std::cell::RefCell;
use std::sync::Arc;

use crate::member_line_text::member_line_text;
use resolve_run_scope::{RunLruMemo, remembered_in_run};
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Classes one thread keeps for a run. An entry is one class's member lines, a small copy of part
/// of its file; a large repo asks the same few classes thousands of times (every member reference
/// through `class_member_type`), and an evicted class costs only one re-read of its range.
const KEEP: usize = 4096;

/// The class's own member-declaration lines, each with the brace depth it starts at (fork
/// `classMemberLines`): the header (depth 0, a primary constructor's parameters) and the body
/// (depth 1), with string contents emptied to `""` and comments dropped (`member_line_text`);
/// method, accessor and indexer bodies and nested types are deeper and left out, as are blank
/// lines. An unreadable file reads as blank lines, so it declares nothing.
///
/// Within a resolver run each thread remembers the last `KEEP` answers, keyed by path, start line
/// and end line (`remembered_in_run`), as the fork keeps one map per context, keyed by class id
/// (`MEMBER_LINES`, name-matcher.ts:23296-23333), cleared in `clearNameMatcherMemos`; the `KEEP`
/// bound is the port's. A new run starts from an empty memo, and outside a run nothing is
/// remembered. An unreadable file's answer is not remembered.
pub(crate) fn class_member_lines_shared(
    cls: &Node,
    ctx: &dyn ResolutionContext,
) -> Arc<[(String, u32)]> {
    thread_local! {
        static ANSWERS: RefCell<RunLruMemo<Arc<[(String, u32)]>>> =
            RefCell::new(RunLruMemo::new(KEEP));
    }
    let Some(lines) = file_lines(ctx, &cls.file_path) else {
        return member_lines(cls, &[]).into();
    };
    let key = format!("{}\0{}\0{}", cls.file_path, cls.start_line, cls.end_line);
    remembered_in_run(&ANSWERS, &key, || member_lines(cls, &lines).into())
}

/// `cls`'s member lines read from its file's `lines`; a line past their end reads as blank.
fn member_lines(cls: &Node, lines: &[String]) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut depth: u32 = 0;
    let mut in_comment = false;
    for line in cls.start_line..=cls.end_line {
        let raw = lines
            .get(line as usize - 1)
            .map(String::as_str)
            .unwrap_or("");
        let Some((text, open)) = member_line_text(raw, in_comment) else {
            continue;
        };
        in_comment = open;
        if depth <= 1 && !text.trim().is_empty() {
            out.push((text.clone(), depth));
        }
        for ch in text.chars() {
            match ch {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    out
}
