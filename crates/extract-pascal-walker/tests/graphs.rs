mod support;
use extract_base::tree_sitter::extract_tree_sitter;
use extract_pascal_walker::PascalExtractor;
use support::{compare, compare_path};

macro_rules! check {
    ($case:literal) => {
        compare(
            include_str!(concat!("../../extract-pascal/fixtures/fork_cases/", $case, ".pas")),
            include_str!(concat!("../../extract-pascal/fixtures/fork_cases/", $case, ".pas.fork.rows")),
        )
    };
}

#[test]
fn unnamed_program_uses_filename() {
    let source = include_str!("../../extract-pascal/fixtures/fork_cases/extraction/unnamed_program.pas");
    let graph = extract_tree_sitter("Console.dpr", source, &PascalExtractor);
    assert_eq!(graph.nodes.iter().find(|n| n.kind == shared::NodeKind::Module).unwrap().name, "Console");
    compare_path(
        "Console.dpr",
        source,
        include_str!("../../extract-pascal/fixtures/fork_cases/extraction/unnamed_program.pas.fork.rows"),
    );
}

#[test]
fn authentication_classes_and_imports() {
    check!("extraction/uauth");
}

#[test]
fn records_enums_and_nested_types() {
    check!("extraction/utypes");
}

#[test]
fn calls_in_receivers_arguments_and_callbacks() {
    check!("chained_calls/receiver");
    check!("chained_calls/callback");
}

#[test]
fn fluent_chains_keep_the_factory_and_typecast_receivers() {
    check!("chained_calls/fluent");
    check!("chained_calls/factory");
    check!("chained_calls/typecast");
}

#[test]
fn expression_and_statement_calls() {
    check!("chained_calls/every_context");
}

#[test]
fn parameter_attributes_survive_in_written_signatures() {
    check!("param_attributes/min");
    check!("param_attributes/people");
}

#[test]
fn typed_loops_and_anonymous_methods() {
    check!("for_in_var/generic");
}

#[test]
fn nested_routines_keep_their_scope_and_constant_reads() {
    check!("nested_routines/host_132");
    check!("nested_routines/host_258");
    check!("nested_routines/values");
}

#[test]
fn broken_scripts_and_partial_trees_keep_local_owners() {
    check!("nested_routines/broken_script");
    check!("reference_boundaries/line_932");
}

#[test]
fn recovery_after_lost_unit_and_class_headers() {
    check!("system_calls/line_488");
    check!("system_calls/line_511");
    check!("system_calls/line_610");
    check!("system_calls/line_636");
}

#[test]
fn parenthesis_free_calls_exclude_data_and_locally_shadowed_names() {
    check!("parenless_calls/line_215");
    check!("parenless_calls/line_717");
}

#[test]
fn initialization_and_finalization_calls() {
    check!("parenless_calls/line_623");
}

#[test]
fn method_pointers_and_event_handlers() {
    check!("parenless_calls/line_403");
    check!("parenless_calls/line_526");
}

#[test]
fn intrinsics_and_shadowed_system_names() {
    check!("system_calls/line_88");
    check!("system_calls/line_156");
}

#[test]
fn qualified_units_and_overloaded_receivers() {
    check!("reference_boundaries/line_584");
    check!("reference_boundaries/line_66");
}

#[test]
fn inherited_constructors_and_chained_dereferences() {
    check!("reference_boundaries/line_85_inherited");
    check!("reference_boundaries/line_836");
    check!("reference_boundaries/line_906");
}

#[test]
fn with_statements_and_indexed_receivers() {
    check!("reference_boundaries/line_877");
    check!("reference_boundaries/line_288");
}

#[test]
fn inline_shadowing_and_forward_nested_routines() {
    check!("reference_boundaries/line_255");
    check!("reference_boundaries/line_983");
}

#[test]
fn conditional_bodies_retain_calls_on_both_branches() {
    check!("delphi_syntax/alternatives");
    check!("delphi_syntax/assembler");
}

#[test]
fn include_fragment() {
    compare_path(
        "Os.windows.inc",
        include_str!("../../extract-pascal/fixtures/fork_cases/system_calls/line_582.pas"),
        include_str!("../../extract-pascal/fixtures/fork_cases/system_calls/line_582.pas.fork.rows"),
    );
}
