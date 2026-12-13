# Conditions

- read_scopes starts empty input at byte zero with no bindings: tests/boundaries.rs::source_bindings
- read_scopes records line starts, parameters and local names: tests/boundaries.rs::source_bindings
- read_scopes ignores wildcards and declarations inside comments and strings: tests/boundaries.rs::source_bindings
