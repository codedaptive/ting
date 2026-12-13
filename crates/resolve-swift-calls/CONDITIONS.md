# Conditions

- A supertype behind an external modules qualifier gets no target: tests/gate_swift_type_target.rs::a_supertype_behind_an_external_modules_qualifier_gets_no_target
- A bare nested type out of scope is dropped and other languages pass: tests/gate_swift_type_target.rs::a_bare_nested_type_out_of_scope_is_dropped_and_other_languages_pass
- Own and inherited members land and a missing one lands nowhere: tests/resolve_swift_type_call.rs::own_and_inherited_members_land_and_a_missing_one_lands_nowhere
- Labels pick an overload else the first declared: tests/resolve_swift_type_call.rs::labels_pick_an_overload_else_the_first_declared
- The member of the type the path names whole or shortened: tests/resolve_swift_type_path_call.rs::the_member_of_the_type_the_path_names_whole_or_shortened
- A reducer enums generated state names its case: tests/resolve_swift_type_path_call.rs::a_reducer_enums_generated_state_names_its_case
- An external member of a project type gives one references edge: tests/swift_unresolved_type_member_edges.rs::an_external_member_of_a_project_type_gives_one_references_edge
- A declared member an alias or an unknown type gives none: tests/swift_unresolved_type_member_edges.rs::a_declared_member_an_alias_or_an_unknown_type_gives_none
