# Conditions

- rust_path_head handles absolute paths and rejects unbalanced or trailing syntax: tests/boundaries.rs::type_syntax
- rust_impl_self_type skips parameters, trait and lifetime but keeps the reference flag: tests/boundaries.rs::type_syntax
- rust_impl_self_type refuses non-impl headers and incomplete parameters: tests/boundaries.rs::type_syntax
- rust_is_std_wrapper_path permits only bare paths and standard roots: tests/boundaries.rs::type_syntax
- rust_is_primitive_type requires a whole primitive name: tests/boundaries.rs::type_syntax
- rust_name_captures escapes metacharacters and never builds the regex for an absent name: tests/boundaries.rs::type_syntax
- rust_alias_target and rust_derived_names decline missing files and read local declarations: tests/boundaries.rs::type_sites
- rust_self_type and rust_deref_target decline absent implementations: tests/boundaries.rs::type_sites
- rust_generic_bounds leaves missing source unbound: tests/boundaries.rs::type_sites
- rust_read_type separates borrowed wrappers, opaque names, unread placeholders and trait objects: tests/boundaries.rs::type_sites
