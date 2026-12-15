# extract-preparse-kotlin

## KotlinExtractor
- Destructuring keeps calls in scope without minting local nodes → tests/contracts/declarations/properties.rs::destructuring_keeps_calls_in_scope_without_minting_local_nodes
- Kotlin accessors attribute calls to property → tests/contracts/declarations/properties.rs::zit_kotlin_accessors_attribute_calls_to_property
- Kotlin property initializer calls belong to property → tests/contracts/declarations/properties.rs::zit_kotlin_property_initializer_calls_belong_to_property
- Kotlin classifies interface enum and class → tests/contracts/declarations/properties.rs::zit_kotlin_classifies_interface_enum_and_class
- Kotlin extension receiver qualifies function → tests/contracts/declarations/properties.rs::zit_kotlin_extension_receiver_qualifies_function
- Kotlin function signature and return type → tests/contracts/declarations/properties.rs::zit_kotlin_function_signature_and_return_type
- Kotlin property visibility → tests/contracts/declarations/properties.rs::zit_kotlin_property_visibility
- Kotlin expect actual decorators → tests/contracts/declarations/properties.rs::zit_kotlin_expect_actual_decorators
- Kotlin new syntax rewrites preserve enclosing methods → tests/contracts/declarations/properties.rs::zit_kotlin_new_syntax_rewrites_preserve_enclosing_methods
- Kotlin split constructor rewrite keeps method owner → tests/contracts/declarations/properties.rs::zit_kotlin_split_constructor_rewrite_keeps_method_owner
- Kotlin infix e call preserves enclosing methods → tests/contracts/declarations/properties.rs::zit_kotlin_infix_e_call_preserves_enclosing_methods
- Kotlin suspend is async → tests/contracts/declarations.rs::zit_kotlin_suspend_is_async
- Kotlin fun interface and method → tests/contracts/declarations.rs::zit_kotlin_fun_interface_and_method
- Kotlin fun interface does not swallow following interface → tests/contracts/declarations.rs::zit_kotlin_fun_interface_does_not_swallow_following_interface
- Kotlin fun interface with annotated method → tests/contracts/declarations.rs::zit_kotlin_fun_interface_with_annotated_method
- Kotlin parent interface keeps methods with nested fun interface → tests/contracts/declarations.rs::zit_kotlin_parent_interface_keeps_methods_with_nested_fun_interface
- A package qualifies declarations only when present → tests/contracts/declarations.rs::a_package_qualifies_declarations_only_when_present
- Import names exclude the alias or wildcard but signatures keep them → tests/contracts/declarations.rs::import_names_exclude_the_alias_or_wildcard_but_signatures_keep_them
- Kotlin property kind follows enclosing scope → tests/contracts/declarations.rs::zit_kotlin_property_kind_follows_enclosing_scope
- A misparsed nested interface still has a body → tests/contracts/recovery.rs::a_misparsed_nested_interface_still_has_a_body

- The Kotlin adapter passes the shared language contract → tests/language.rs::kotlin_grammar
