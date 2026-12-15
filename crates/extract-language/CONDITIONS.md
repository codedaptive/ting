# extract-language

## extract_language_source and extract_language_source_with
- Kernel and component results have no fallback flag → tests/contracts/defer_fallback.rs::fallback_only_identifies_walker_results
- A recovered syntax tree sets the fallback flag → tests/contracts/defer_fallback.rs::fallback_only_identifies_walker_results
- Deferred files match the reference walkers in emission order → tests/contracts/defer_fallback.rs::deferred_files_match_the_forks_walkers_in_emission_order
- Successful parses retain the kernel nodes, edges, references and errors → tests/contracts/defer_fallback.rs::clean_files_keep_the_kernel_result
- Deep Swift nesting on a small stack recovers or returns a deferral without a crash → tests/contracts/defer_fallback.rs::defer_fallback_deep_swift_is_safe_on_a_small_stack
- A set token cancels before kernel, native, component or recovery dispatch → tests/contracts/dispatch.rs::cancellation_precedes_language_dispatch
- Go preserves its deferral when cancellation is unset → tests/contracts/dispatch.rs::unset_token_preserves_go_defer
- Clean Rust appends macro calls after kernel refs → tests/contracts/dispatch.rs::clean_rust_appends_macro_calls_after_kernel_refs
- Deferred Rust walker also appends macro calls → tests/contracts/dispatch.rs::deferred_rust_walker_also_appends_macro_calls
- Clean and deferred Rust emit each route and catcher once → tests/contracts/dispatch.rs::clean_and_deferred_rust_emit_each_route_and_catcher_once
- Lua recovery preserves the expected Luvit core symbols and line ranges → tests/contracts/lua.rs::zit_walker_fallback_lua_luvit_core_rows
- A deferred Python file yields symbols through recovery → tests/contracts/python.rs::zit_walker_fallback_python_deferred_file
- Globset macro calls keep the function or file owner → tests/contracts/rust_macro_calls.rs::globset_macro_calls_keep_the_function_or_file_owner
