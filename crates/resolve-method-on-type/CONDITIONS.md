# Conditions

- match_chain preserves the original Go call after bare lookup: tests/chains.rs::factory_without_return_rebinds_the_bare_go_result
- match_chain skips unsupported languages: tests/chains.rs::factory_without_return_rebinds_the_bare_go_result
- match_scoped_call_chain leaves other languages open: tests/chains.rs::factory_without_return_rebinds_the_bare_go_result
- match_scoped_call_chain cannot invent a missing method: tests/chains.rs::rust_factory_self_requires_a_method_on_its_own_type
- match_chain uses the factory owner for Rust Self at 0.85: tests/chains.rs::rust_factory_self_requires_a_method_on_its_own_type
- methods_of keeps only qualified methods in the same language family: tests/chains.rs::class_pins_and_supertype_generations_control_the_search
- resolve_method_on_pinned_type prefers a matching import file: tests/chains.rs::class_pins_and_supertype_generations_control_the_search
- resolve_method_on_pinned_type falls back to local order for a missing pin: tests/chains.rs::class_pins_and_supertype_generations_control_the_search
- resolve_method_on_type requires a unique function reference: tests/chains.rs::class_pins_and_supertype_generations_control_the_search
- supertype_names refreshes an empty cached answer when an edge is recorded: tests/chains.rs::class_pins_and_supertype_generations_control_the_search
- supertype_names includes conformances supplied by the resolver: tests/chains.rs::resolver_conformances_and_overload_filters_precede_ambiguity
- resolve_method_on_type narrows methods before rejecting ambiguous function references: tests/chains.rs::resolver_conformances_and_overload_filters_precede_ambiguity
