# resolve-const-alias

- alias_may_name skips irrelevant languages and kinds → tests/alias_may_name.rs::alias_gate
- At 64 distinct names a lookup is required → tests/alias_may_name.rs::alias_gate
- Duplicates do not count toward the limit → tests/alias_may_name.rs::alias_gate
- Above 64 names the answer is true without reading → tests/alias_may_name.rs::alias_gate
- Only JS-family constants and variables are queried → tests/alias_may_name.rs::alias_gate
- A matching initializer path admits functions, methods, components and values → tests/alias_may_name.rs::alias_gate
- A partial name or missing initializer prefix fails → tests/alias_may_name.rs::alias_gate
- A graph failure propagates → tests/alias_may_name.rs::alias_gate
- const_alias_edges links a local top-level function → tests/alias_may_name.rs::aliases_link_functions_but_not_cycles_or_calls
- A value cycle without a function contributes no edges → tests/alias_may_name.rs::aliases_link_functions_but_not_cycles_or_calls
- has_const_alias_shape accepts a JS-family alias → tests/alias_may_name.rs::aliases_link_functions_but_not_cycles_or_calls
- A call or a non-JS file fails the shape gate → tests/alias_may_name.rs::aliases_link_functions_but_not_cycles_or_calls
