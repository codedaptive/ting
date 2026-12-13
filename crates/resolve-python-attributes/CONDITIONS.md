# Conditions

- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- Attr call self constructor and same file metadata: tests/python_attributes.rs::attr_call_self_constructor_and_same_file_metadata
- Attr call suffix from import: tests/python_attributes.rs::attr_call_suffix_from_import
- Attr call inherited method: tests/python_attributes.rs::attr_call_inherited_method
- Attr call unique subclass method: tests/python_attributes.rs::attr_call_unique_subclass_method
- Attr call runtime list is authoritative no edge: tests/python_attributes.rs::attr_call_runtime_list_is_authoritative_no_edge
- Attr call absent attribute and deep chain stay open: tests/python_attributes.rs::attr_call_absent_attribute_and_deep_chain_stay_open
- Attr call project namespace alone stops fallback: tests/python_attributes.rs::attr_call_project_namespace_alone_stops_fallback
