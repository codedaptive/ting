# extract-vbnet

## VbnetExtractor
- VB.NET structure contains every member → tests/contracts/vbnet_bodies.rs::zit_vbnet_structure_contains_every_member
- Member bodies and initializers own their references → tests/contracts/vbnet_bodies.rs::member_bodies_and_initializers_own_their_references
- VB.NET object construction but not array construction → tests/contracts/vbnet_creation.rs::zit_vbnet_object_construction_but_not_array_construction
- Types and members ignore keyword case → tests/contracts/vbnet_extraction.rs::types_and_members_ignore_keyword_case
- VB.NET namespace qualification → tests/contracts/vbnet_extraction.rs::zit_vbnet_namespace_qualification
- References keep their kinds and names → tests/contracts/vbnet_extraction.rs::references_keep_their_kinds_and_names
- VB.NET no trailing newline → tests/contracts/vbnet_extraction.rs::zit_vbnet_no_trailing_newline
- An alias is skipped for the namespace it names → tests/contracts/vbnet_extraction.rs::zut_an_alias_is_skipped_for_the_namespace_it_names
- VB.NET keyword prefixed field and method names → tests/contracts/vbnet_keywords.rs::zit_vbnet_keyword_prefixed_field_and_method_names
- VB.NET modifiers do not split identifiers → tests/contracts/vbnet_keywords.rs::zit_vbnet_modifiers_do_not_split_identifiers
- VB.NET field modifiers and visibility → tests/contracts/vbnet_keywords.rs::zit_vbnet_field_modifiers_and_visibility
- VB.NET new constructor and prefixed methods → tests/contracts/vbnet_keywords.rs::zit_vbnet_new_constructor_and_prefixed_methods
- VB.NET keyword prefixed statements → tests/contracts/vbnet_keywords.rs::zit_vbnet_keyword_prefixed_statements
- VB.NET attributes start the class → tests/contracts/vbnet_keywords.rs::zit_vbnet_attributes_start_the_class
- Member modifiers and return types survive extraction → tests/contracts/vbnet_metadata.rs::member_modifiers_and_return_types_survive_extraction
- VB.NET bare member scope preconditions → tests/contracts/vbnet_preconditions.rs::zit_vbnet_bare_member_scope_preconditions
- VB.NET shared member reference preconditions → tests/contracts/vbnet_preconditions.rs::zit_vbnet_shared_member_reference_preconditions
- VB.NET project and receiver call preconditions → tests/contracts/vbnet_preconditions.rs::zit_vbnet_project_and_receiver_call_preconditions
- VB.NET standard method call precondition → tests/contracts/vbnet_preconditions.rs::zit_vbnet_standard_method_call_precondition
- Reads keep receiver paths and exclude method calls → tests/contracts/vbnet_reads.rs::reads_keep_receiver_paths_and_exclude_method_calls
- VB.NET qualified new is not split into reads → tests/contracts/vbnet_reads.rs::zit_vbnet_qualified_new_is_not_split_into_reads
- VB.NET xml literal keeps following methods → tests/contracts/vbnet_scanner.rs::zit_vbnet_xml_literal_keeps_following_methods
- VB.NET multiline linq → tests/contracts/vbnet_scanner.rs::zit_vbnet_multiline_linq
- VB.NET mustoverride members → tests/contracts/vbnet_scanner.rs::zit_vbnet_mustoverride_members
- VB.NET nullable declarator → tests/contracts/vbnet_scanner.rs::zit_vbnet_nullable_declarator
- Pre parse adds only a missing final newline → tests/contracts/vbnet_scanner.rs::pre_parse_adds_only_a_missing_final_newline

- The Vbnet adapter passes the shared language contract → tests/language.rs::vbnet_grammar
