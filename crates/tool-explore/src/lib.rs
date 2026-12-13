//! Explore context algorithms, handlers and tool registration.

pub mod explore {
    pub mod context {
        pub use tool_explore_context::{
            build_call_paths_section, build_low_confidence_note, build_task_context, format_bytes,
            format_context_as_json, format_context_as_markdown, BuildContextOptions, CodeBlock, ContextStats,
            TaskContext, LOW_CONFIDENCE_MARKER,
        };
        pub use tool_explore_retrieval::{
            expand_context, extract_symbols_from_query, find_relevant_context, FindRelevantContextOptions,
            RelevantContext,
        };
    }
    pub mod dedup {
        pub use tool_explore_dedup::{
            dedupe_range, explore_dedup_enabled, file_fingerprint, format_back_reference, format_spans,
            intersect_range, merge_ranges, served_ranges_for_file, subtract_range, symbols_in_spans,
            with_explore_dedup, RangeDedup,
        };
    }
    pub mod diagnostics {
        pub use tool_explore_diagnostics::{
            attribute_source_bytes, get_explore_budget, get_explore_output_budget, ExploreCandidateMeta,
            ExploreDiagnosticFile, ExploreDiagnostics, ExploreOutputBudget,
        };
        pub use tool_explore_report::render_diagnostic_table;
    }
    pub mod dynamic {
        pub use tool_explore_dynamic::{scan_dynamic_dispatch, BoundaryMatch};
    }
    pub mod session {
        pub use tool_explore_session::{
            coalesce_ranges, explore_project_key, ranges_cover, view_for_project, ExploreCallRecord,
            ExploreEmission, ExploreFileEmission, ExploreLineRange, ExploreProjectState, ExploreSessionState,
            ExploreSessionView, EXPLORE_SESSION_LIMITS,
        };
    }
    pub mod source {
        pub use tool_explore_notes::{
            bias_header_symbols, elided_body_note, elided_wanted_spans, explore_completeness_notes,
            file_section_header, fit_explore_epilogue, format_gap_marker, join_parts_with_named_gaps,
            room_for_lines, shortest_unique_suffixes, symbols_between_ranges, symbols_not_in_ranges,
            ElidedSymbolRef, EpilogueOptions, ExplorePartialFile, ExploreWantedSpan, FittedEpilogue,
            HeaderSymbols,
        };
        pub use tool_explore_source::{
            centered_window_of, head_window_of, number_source_lines, prove_emitted_ranges, render_source_range,
            rendered_span_cost, source_line_cost, window_to_ceiling, SourcePart, SourceView, BARE_GAP_MARKER,
            MIN_WINDOW_LINES, SPINE_WINDOW,
        };
    }
}
pub mod handlers {
    pub mod explore {
        pub use tool_explore_controller::{build_explore, explore_definition, handle_explore};
    }
}
pub mod registry {
    pub use tool_explore_registry::explore_tool;
}
