// codechi:test zit
use super::test_support::*;
use super::{extract_tree_sitter, ExtractorContext, LanguageHooks};
use ::shared::{ExtractionError, Severity};
use std::panic::{catch_unwind, AssertUnwindSafe};
use tree_sitter::Node;

struct CancelOnFirstVisit;

impl LanguageHooks for CancelOnFirstVisit {
    fn visit_node(&self, _node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.cancel.set();
        false
    }
}

#[test]
fn hook_cancel_through_never_cancelled_wrapper_returns_parse_error_result() {
    let config = Config {
        hooks: Box::new(CancelOnFirstVisit),
        ..Default::default()
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
        extract_tree_sitter("src/test.rs", "fn first() {} fn second() {}", &config)
    }));
    assert!(result.is_ok(), "the wrapper must not panic on cancellation");
    let result = result.unwrap();
    assert!(result.nodes.is_empty());
    assert!(result.edges.is_empty());
    assert!(result.unresolved_references.is_empty());
    assert_eq!(
        result.errors,
        vec![ExtractionError {
            message: "Parse error: extraction cancelled".into(),
            file_path: Some("src/test.rs".to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }]
    );
}

#[test]
fn generic_file_span_and_optional_fields_match_the_native_walker_contract() {
    let result = run("\n\n", &Config::default());
    let file = &result.nodes[0];
    assert_eq!(
        (&*file.id, &*file.name, &*file.qualified_name),
        ("file:src/test.rs", "test.rs", "src/test.rs")
    );
    assert_eq!(
        (
            file.start_line,
            file.end_line,
            file.start_column,
            file.end_column
        ),
        (1, 3, 0, 0)
    );
    assert_eq!(file.is_exported, Some(false));
    assert!(file.signature.is_none() && file.is_async.is_none() && file.visibility.is_none());
    assert!(result.edges.is_empty() && result.errors.is_empty());
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "core_state/recovery_u2_lifecycle.rs"]
mod recovery_u2_lifecycle;
#[path = "core_state/recovery_u2_controls_lists.rs"]
mod recovery_u2_controls_lists;
#[path = "core_state/recovery_u2_controls_hooks.rs"]
mod recovery_u2_controls_hooks;
#[path = "core_state/recovery_u2_controls_metadata.rs"]
mod recovery_u2_controls_metadata;
#[path = "core_state/recovery_u2_controls_options.rs"]
mod recovery_u2_controls_options;
#[path = "core_state/recovery_u2_context_members.rs"]
mod recovery_u2_context_members;
#[path = "core_state/recovery_u2_import_info.rs"]
mod recovery_u2_import_info;
#[path = "core_state/recovery_u2_joins.rs"]
mod recovery_u2_joins;
