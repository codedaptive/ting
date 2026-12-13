# Conditions

- owner_name keeps the last dotted segment: tests/words.rs::owner_and_link_use_the_last_named_segment
- owner_name returns none for absent or empty owners: tests/words.rs::owner_and_link_use_the_last_named_segment
- receiver_link drops a trailing multi-letter constant: tests/words.rs::owner_and_link_use_the_last_named_segment
- receiver_link preserves empty, ordinary and one-letter links: tests/words.rs::owner_and_link_use_the_last_named_segment
- shares_receiver_word accepts an owner word with a numeric suffix and rejects unrelated words: tests/words.rs::owner_and_link_use_the_last_named_segment
- split_camel_case separates acronyms and skips one-letter words: tests/words.rs::owner_and_link_use_the_last_named_segment
- is_method_owner_kind accepts classes and Scala modules and rejects methods or Java modules: tests/words.rs::type_rules_distinguish_language_and_kind
- keeps_type_receiver_open requires a type for Java and admits Ruby functions: tests/words.rs::type_rules_distinguish_language_and_kind
- names_external_type distinguishes Go, Rust Self and Pascal type prefixes: tests/words.rs::type_rules_distinguish_language_and_kind
- names_external_type excludes qualified names: tests/words.rs::type_rules_distinguish_language_and_kind
- is_word requires nonempty ASCII word characters: tests/words.rs::separators_and_method_suffixes_are_distinct
- split_method_ref separates dotted selectors and scoped calls: tests/words.rs::separators_and_method_suffixes_are_distinct
- split_method_ref rejects empty, chained and incomplete names: tests/words.rs::separators_and_method_suffixes_are_distinct
- split_ruby_method_ref permits bang and predicate suffixes on nonempty methods: tests/words.rs::separators_and_method_suffixes_are_distinct
- split_ruby_method_ref preserves ordinary scoped calls: tests/words.rs::separators_and_method_suffixes_are_distinct
- is_rust_module_item_kind admits type, function and value declarations: tests/words.rs::module_items_have_independent_visibility
- is_rust_module_item_kind excludes methods, variants and modules: tests/words.rs::module_items_have_independent_visibility
