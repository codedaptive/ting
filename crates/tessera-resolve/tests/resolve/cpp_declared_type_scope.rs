//! Declared-type lookup for the doctest.hpp shapes in the fork's C++ parity edges.

use ::resolve_driver::ReferenceResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};

fn doctest_project() -> MemoryContext {
    let mut lines = vec![""; 5800];
    for (line, text) in [
        (587, "class String {};"),
        (714, "enum Enum {};"),
        (808, "struct TestCaseData {};"),
        (824, "struct AssertData {"),
        (873, "struct SubcaseSignature {};"),
        (893, "struct ContextOptions {"),
        (1614, "struct TestCase {};"),
        (3372, "using type = int;"),
        (3374, "using type = long;"),
        (3378, "using ticks_t = timer_large_integer::type;"),
        (3401, "struct Timer {};"),
        (3421, "using Atomic = int;"),
        (3439, "class MultiLaneAtomic {};"),
        (3500, "struct TestRunStats {};"),
        (3501, "struct CurrentTestCaseStats {};"),
        (3510, "using namespace doctest::detail;"),
        (3511, "struct ContextState : ContextOptions, TestRunStats, CurrentTestCaseStats {"),
        (5051, "class XmlWriter {};"),
        (5709, "struct JUnitReporter : public IReporter {"),
    ] {
        lines[line - 1] = text;
    }
    let mut ctx = MemoryContext::default();
    ctx.add_file("test/doctest.hpp", &lines.join("\n"));
    for (id, kind, qualified, line) in [
        ("string", NodeKind::Class, "doctest::String", 587),
        ("enum", NodeKind::Enum, "doctest::assertType::Enum", 714),
        ("case_data", NodeKind::Struct, "doctest::TestCaseData", 808),
        ("assert", NodeKind::Struct, "doctest::AssertData", 824),
        ("subcase", NodeKind::Struct, "doctest::SubcaseSignature", 873),
        ("options", NodeKind::Struct, "doctest::ContextOptions", 893),
        ("case", NodeKind::Struct, "doctest::detail::TestCase", 1614),
        ("case_variable", NodeKind::Variable, "doctest::detail::TestCase", 1614),
        ("early_type", NodeKind::TypeAlias, "doctest::detail::timer_large_integer::type", 3372),
        ("late_type", NodeKind::TypeAlias, "doctest::detail::timer_large_integer::type", 3374),
        ("ticks", NodeKind::TypeAlias, "doctest::detail::ticks_t", 3378),
        ("timer", NodeKind::Struct, "doctest::detail::Timer", 3401),
        ("atomic", NodeKind::TypeAlias, "doctest::detail::Atomic", 3421),
        ("multi", NodeKind::Class, "doctest::detail::MultiLaneAtomic", 3439),
        ("run_stats", NodeKind::Struct, "doctest::TestRunStats", 3500),
        ("case_stats", NodeKind::Struct, "doctest::CurrentTestCaseStats", 3501),
        ("state", NodeKind::Struct, "doctest::detail::ContextState", 3511),
        ("xml", NodeKind::Class, "doctest::XmlWriter", 5051),
        ("junit", NodeKind::Struct, "doctest::JUnitReporter", 5709),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap(), qualified, "test/doctest.hpp", Language::Cpp, line);
        n.end_line = if id == "state" { 3540 } else if id == "junit" { 5800 } else { line };
        ctx.add_node(n);
    }
    for base in ["options", "run_stats", "case_stats"] {
        ctx.record_supertype("state", base);
    }
    ctx.record_unresolved_supertype("junit", "IReporter");
    ctx
}

macro_rules! doctest_scope_cases {
    ($( $case:ident: ($holder:literal, $name:literal, $line:literal, $target:literal) ),+ $(,)?) => {
        pub(crate) const DOCTEST_SCOPE_CASES: &[crate::Case] = &[
            $((stringify!($case), || {
                let ctx = doctest_project();
                let r = uref($holder, $name, EdgeKind::References.into(), "test/doctest.hpp", Language::Cpp, $line);
                let found = ReferenceResolver::new(&ctx).resolve_one(&r)
                    .map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by));
                assert_eq!(found, Some(($target.to_string(), 0.9, ResolvedBy::QualifiedName)), stringify!($case));
            }),)+
        ];
    };
}

doctest_scope_cases! {
    state_timer: ("state", "Timer", 3522, "timer"),
    state_multi_lane_atomic: ("state", "MultiLaneAtomic", 3513, "multi"),
    state_string: ("state", "String", 3516, "string"),
    state_subcase: ("state", "SubcaseSignature", 3528, "subcase"),
    state_atomic: ("state", "Atomic", 3532, "atomic"),
    junit_string: ("junit", "String", 5714, "string"),
    junit_xml: ("junit", "XmlWriter", 5711, "xml"),
    junit_timer: ("junit", "Timer", 5713, "timer"),
    junit_options: ("junit", "ContextOptions", 5795, "options"),
    junit_case_data: ("junit", "TestCaseData", 5796, "case_data"),
    assert_enum: ("assert", "assertType::Enum", 828, "enum"),
    options_case: ("options", "detail::TestCase", 898, "case"),
    ticks_type: ("ticks", "timer_large_integer::type", 3378, "late_type"),
}
