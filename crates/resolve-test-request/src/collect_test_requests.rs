//! `collect_test_requests`: a test file's requests with readable paths (fork 4fdda779, tier-synthesizer.ts:1119-1177).

use std::collections::HashMap;

use crate::has_test_request_pattern::has_test_request_pattern;
use crate::jvm_request_calls::jvm_request_calls;
use crate::php_request_calls::php_request_calls;
use crate::read_request_path::read_request_path;
use crate::test_request_path::test_request_path;
use crate::test_site::TestSite;
use resolve_synthesis_graph::{enclosing_fn, make_line_at};
use ::resolve_base_model::context::ResolutionContext;
use ::shared::{Language, Node, NodeKind};
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// The requests in test file `file` whose path argument starts with a literal and keeps a literal segment, in the
/// order the fork's passes find them, each from its enclosing method or function (the file node when there is
/// none). PHP files read Laravel and Pest calls, others Spring's; `.kt` and `.kts` read as Kotlin, the rest as Java.
/// `helpers` remembers `is_request_helper`'s answers across files (4fdda779 :1119-1177).
pub(crate) fn collect_test_requests(
    ctx: &dyn ResolutionContext,
    file: &str,
    helpers: &mut HashMap<String, bool>,
) -> Vec<TestSite> {
    let Some(content) = ctx.read_file(file) else {
        return Vec::new();
    };
    if !has_test_request_pattern(file, &content) {
        return Vec::new();
    }
    let lang = if file.ends_with(".php") {
        Language::Php
    } else if file.ends_with(".kt") || file.ends_with(".kts") {
        Language::Kotlin
    } else {
        Language::Java
    };
    let safe = strip_comments_for_regex(
        &content,
        if lang == Language::Php {
            CommentLang::Php
        } else {
            CommentLang::Java
        },
    );
    let calls = if lang == Language::Php {
        php_request_calls(ctx, &safe, helpers)
    } else {
        jvm_request_calls(&safe)
    };
    let line_of = make_line_at(&safe, 1);
    let mut nodes: Option<Vec<Node>> = None;
    calls
        .into_iter()
        .filter_map(|call| {
            let path = test_request_path(&read_request_path(&safe, call.arg_at, lang)?)?;
            let line = line_of(call.index);
            let nodes = nodes.get_or_insert_with(|| ctx.get_nodes_in_file(file));
            let from = enclosing_fn(nodes, line)
                .or_else(|| nodes.iter().find(|node| node.kind == NodeKind::File))?;
            // The fork counts UTF-16 units of its stripped text, which keeps the source's UTF-16 length; the Rust
            // strip keeps byte length instead, so the units are counted in the source, at the same byte offsets.
            let line_start = content[..call.index]
                .rfind('\n')
                .map_or(0, |newline| newline + 1);
            Some(TestSite {
                from: from.clone(),
                line,
                column: u32::try_from(content[line_start..call.index].encode_utf16().count())
                    .unwrap_or(u32::MAX),
                callee: call.callee,
                method: call.method.to_uppercase(),
                segs: path.segs,
                display: path.display,
            })
        })
        .collect()
}
