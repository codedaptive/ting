# extract-objc

## ObjcExtractor
- Selectors and static class methods → tests/cases/classes.rs::selectors_and_static_class_methods
- Interface and implementation share the class scope → tests/cases/classes.rs::interface_and_implementation_share_the_class_scope
- Property names come from declarators → tests/cases/classes.rs::property_names_come_from_declarators
- Import names exclude delimiters → tests/cases/classes.rs::import_names_exclude_delimiters
- Return types skip qualifiers and non class types → tests/cases/classes.rs::return_types_skip_qualifiers_and_non_class_types
- Typedefs with bodies emit the underlying kind → tests/cases/classes.rs::typedefs_with_bodies_emit_the_underlying_kind
- Protocol and class with the same name are distinct → tests/cases/classes.rs::protocol_and_class_with_the_same_name_are_distinct
- An implementation without an interface mints its class → tests/cases/classes.rs::an_implementation_without_an_interface_mints_its_class
- A declaration defines both struct and variable → tests/cases/declarations.rs::a_declaration_defines_both_struct_and_variable
- Unnamed declaration types take the first variable name → tests/cases/declarations.rs::unnamed_declaration_types_take_the_first_variable_name
- Unnamed type in method body uses variable name → tests/cases/declarations.rs::unnamed_type_in_method_body_uses_variable_name
- Macro guarded typedef keeps enum members and class → tests/cases/declarations.rs::macro_guarded_typedef_keeps_enum_members_and_class
- Unnamed struct with unparseable member is still walked → tests/cases/declarations.rs::unnamed_struct_with_unparseable_member_is_still_walked
- Named static struct inside a declaration is extracted → tests/cases/declarations.rs::named_static_struct_inside_a_declaration_is_extracted
- Struct member types emit unresolved references → tests/cases/declarations.rs::struct_member_types_emit_unresolved_references
- Typedef alias emits reference to its named struct → tests/cases/declarations.rs::typedef_alias_emits_reference_to_its_named_struct
- Lone macros no longer swallow the header → tests/cases/macros.rs::lone_macros_no_longer_swallow_the_header
- Lone macros are blanked in place except in method bodies → tests/cases/macros.rs::lone_macros_are_blanked_in_place_except_in_method_bodies
- Foundation enum macro is rewritten before extraction → tests/cases/macros.rs::foundation_enum_macro_is_rewritten_before_extraction
- Attribute macro class and implementation are extracted → tests/cases/macros.rs::attribute_macro_class_and_implementation_are_extracted
- Message references belong to the sending method → tests/cases/messages.rs::message_references_belong_to_the_sending_method
- Typed receiver message is emitted as a call → tests/cases/messages.rs::typed_receiver_message_is_emitted_as_a_call
- Message calls preserve all selector keywords → tests/cases/messages.rs::message_calls_preserve_all_selector_keywords
- A class receiver is also referenced → tests/cases/messages.rs::a_class_receiver_is_also_referenced
- A class factory chain encodes the inner selector → tests/cases/messages.rs::a_class_factory_chain_encodes_the_inner_selector
- Other chains stay bare → tests/cases/messages.rs::other_chains_stay_bare
- File scope declarators and const kinds are extracted → tests/cases/scope.rs::file_scope_declarators_and_const_kinds_are_extracted
- Implementation variable belongs to class but method local is not global → tests/cases/scope.rs::implementation_variable_belongs_to_class_but_method_local_is_not_global
- Implementation comments document declarations and methods → tests/cases/scope.rs::implementation_comments_document_declarations_and_methods
- Method declarations are named by selector → tests/declarations.rs::method_declarations_are_named_by_selector
- Other nodes have no selector → tests/declarations.rs::other_nodes_have_no_selector
- Declarations are read and functions are not → tests/declarations.rs::declarations_are_read_and_functions_are_not

- The Objc adapter passes the shared language contract → tests/language.rs::objc_grammar
