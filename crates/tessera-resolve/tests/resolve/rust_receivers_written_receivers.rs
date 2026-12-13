//! Fork rust-written-receivers.test.ts (f2b04c92, #2614): a Rust call resolves by the type its receiver is written with.
//! Three fixtures as in the fork's `beforeAll`: `issue` (the reporter's crate, verbatim), `variants` (field chains,
//! struct literals and paths through outside types) and `keeps` (the project's own impls on outside types, which
//! those paths still reach). The fork's `callsAt(name, file, line)` is `Graph::calls_on_line`, which reads the
//! `resolvedBy` metadata; heuristic edges are left out as in the fork.
//!
//! Added beyond the fork (marked `added:`): the std chain of `variants` spans lines 79-83 (its `.get("b")` is on
//! line 81), so the fork's line-79 check alone reads nothing. The added check reads the whole chain's lines.

use crate::support::e2e::Graph;

include!("../fixtures/rust/written_receivers.rs");

pub(crate) const CASES: &[crate::Case] = &[
    // fork :407-409 (the issue's line 72, `vis.map.get("a")`).
    graph_case!("rit_a_hashmap_fields_get_is_no_project_method", ISSUE;
        calls_on_line("src/main.rs", 72) => [],
    ),
    // fork :411-413 (line 77, `J::from(i)`).
    graph_case!("rit_j_from_i_under_use_serde_json_value_as_j_is_no_project_method", ISSUE;
        calls_on_line("src/main.rs", 77) => [],
    ),
    // fork :415-418 (line 82 `Xyz { x: 1.0 }.to_val()`, line 89 `Stat { n: 0.0 }.to_val()`).
    graph_case!("rit_a_struct_literal_calls_its_own_types_method", ISSUE;
        calls_on_line("src/main.rs", 82) => ["Xyz::to_val instance-method"],
        calls_on_line("src/main.rs", 89) => ["Stat::to_val instance-method"],
    ),
    // fork :420-424: `names.contains` is a slice's; `o.contains` is Obj's; `Ext::get` is a qualified path.
    graph_case!("rit_keeps_what_was_already_right", ISSUE;
        calls_on_line("src/main.rs", 63) => [],
        calls_on_line("src/main.rs", 87) => ["Obj::contains instance-method"],
        calls_on_line("src/main.rs", 88) => ["Ext::get qualified-name"],
    ),
    ("rit_a_std_field_chain_is_no_project_method", || {
        // fork :427-431: `self.inner.map.get("a")` (line 56) and the std chain at line 79.
        let g = Graph::index(VARIANTS);
        assert_eq!(g.calls_on_line("src/chains.rs", 56), Vec::<String>::new());
        assert_eq!(g.calls_on_line("src/chains.rs", 79), Vec::<String>::new());
        // added: the chain's `.get("b")` is on line 81; no line of the std chain resolves to a project method.
        let chain: Vec<String> = (79..=83)
            .flat_map(|l| g.calls_on_line("src/chains.rs", l))
            .collect();
        assert_eq!(chain, Vec::<String>::new());
    }),
    ("rit_a_project_field_chain_is_that_types_method_not_a_namesake_beside_the_call", || {
        // fork :433-439: `Config::port` on each chain that ends at a `Config` field.
        let g = Graph::index(VARIANTS);
        for line in [60, 64, 70, 75, 88] {
            assert_eq!(
                g.calls_on_line("src/chains.rs", line),
                ["Config::port instance-method"],
                "line {line}"
            );
        }
    }),
    // fork :442-446: `Config { port: 2 }.port()` (line 92) and `(&Config { port: 3 }).port()` (line 96).
    graph_case!("rit_a_struct_literal_is_its_own_types_method_in_parentheses_too", VARIANTS;
        calls_on_line("src/chains.rs", 92) => ["Config::port instance-method"],
        calls_on_line("src/chains.rs", 96) => ["Config::port instance-method"],
    ),
    // fork :448-451: `Shape::Circle { r: 1.0 }.area()` (line 100); `Self { w: 2.0 }.area()` (line 50).
    graph_case!("rit_an_enum_variant_literal_is_the_enums_method_and_self_literal_the_impl_types", VARIANTS;
        calls_on_line("src/chains.rs", 100) => ["Shape::area instance-method"],
        calls_on_line("src/chains.rs", 50) => ["Room::area instance-method"],
    ),
    // fork :453-455: `#[derive(TypedPath)]` implements the trait; its provided method is the target.
    graph_case!("rit_a_struct_literal_reaches_the_method_a_trait_it_derives_provides", VARIANTS;
        calls_on_line("src/chains.rs", 119) => ["TypedPath::with_query_params instance-method"],
    ),
    // fork :459-462: `serde_json::Value::from` (line 5) and `json::Value::from` (line 9).
    graph_case!("rit_a_path_written_out_or_through_a_crates_alias_is_no_project_types_function", VARIANTS;
        calls_on_line("src/paths.rs", 5) => [],
        calls_on_line("src/paths.rs", 9) => [],
    ),
    // fork :464-467: `Value::default()` through `use serde_json::Value` (13), `serde_json::Value::default()` (17).
    graph_case!("rit_a_use_names_or_the_path_writes_is_not_a_project_namesakes", VARIANTS;
        calls_on_line("src/paths.rs", 13) => [],
        calls_on_line("src/paths.rs", 17) => [],
    ),
    // fork :469-473: `impl From<Fail> for PathBuf` (37), `impl Blank for serde_json::Value` (41), `impl Write for Sink` (45).
    graph_case!("rit_still_reaches_the_projects_own_impls_for_that_type_or_of_that_trait", KEEPS;
        calls_on_line("src/main.rs", 37) => ["PathBuf::from qualified-name"],
        calls_on_line("src/main.rs", 41) => ["Value::blank qualified-name"],
        calls_on_line("src/main.rs", 45) => ["Sink::flush instance-method"],
    ),
];
