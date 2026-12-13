# Conditions

- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- A self call answers the callers own method: tests/receiver.rs::a_self_call_answers_the_callers_own_method
- An unread shadow gives its binding line through the dispatcher: tests/receiver.rs::an_unread_shadow_gives_its_binding_line_through_the_dispatcher
- A known return binding answers its types method authoritatively: tests/receiver.rs::a_known_return_binding_answers_its_types_method_authoritatively
- An external type alias path is never the project namesakes function: tests/receiver.rs::an_external_type_alias_path_is_never_the_project_namesakes_function
- A pin receivers blanket self method answers before the held trait: tests/trait_methods.rs::a_pin_receivers_blanket_self_method_answers_before_the_held_trait
- A pin receiver never answers an impl for another wrapper: tests/trait_methods.rs::a_pin_receiver_never_answers_an_impl_for_another_wrapper
- A renamed cross file owner keeps its derived provided method: tests/trait_methods.rs::a_renamed_cross_file_owner_keeps_its_derived_provided_method
- A renamed owner is not lent a namesakes derive in another file: tests/trait_methods.rs::a_renamed_owner_is_not_lent_a_namesakes_derive_in_another_file
- Two glob owners that both derive give no answer: tests/trait_methods.rs::two_glob_owners_that_both_derive_give_no_answer
