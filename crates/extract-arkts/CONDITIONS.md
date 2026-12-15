# Conditions

- `ArktsExtractor` — a component expression calls its component attributes and handlers: tests/cases/calls.rs::a_component_expression_calls_its_component_attributes_and_handlers
- `ArktsExtractor` — a chain on a call result is dotted and other calls fall through: tests/cases/calls.rs::a_chain_on_a_call_result_is_dotted_and_other_calls_fall_through
- `ArktsExtractor` — the innermost call under a leading dot is an attribute: tests/cases/calls.rs::the_innermost_call_under_a_leading_dot_is_an_attribute
- `ArktsExtractor` — a detached chain is dotted with its handlers from the next statement: tests/cases/calls.rs::a_detached_chain_is_dotted_with_its_handlers_from_the_next_statement
- `ArktsExtractor` — only on followed by a capital letter binds a handler: tests/cases/calls.rs::only_on_and_a_capital_binds_handlers
- `ArktsExtractor` — a plain call takes the generic path: tests/cases/calls.rs::a_plain_call_takes_the_generic_path
- `ArktsExtractor` — imports link the module and each local binding: tests/cases/declarations.rs::typescripts_import_hook_comes_through
- `ArktsExtractor` — fields with arrow functions become methods and values remain properties: tests/cases/declarations.rs::typescripts_member_classification_comes_through
- `ArktsExtractor` — decorated declarations carry their decorator names: tests/cases/declarations.rs::decorated_declarations_carry_their_decorator_names
- `ArktsExtractor` — signatures, visibility, export, async and static flags follow the declaration: tests/cases/declarations.rs::typescripts_metadata_comes_through
- `ArktsExtractor` — decorators reference their declarations except on structs: tests/cases/declarations.rs::typescripts_decorates_references_are_kept
- `ArktsExtractor` — typescript types and inheritance survive the arkts walk: tests/cases/declarations.rs::typescript_types_and_inheritance_survive_the_arkts_walk
- Language configurations parse their own sample and agree on hook answers across encodings: tests/language.rs::arkts_grammar

## ArktsExtractor
- ArkTS decorators match fork → tests/contracts/arkts_calls.rs::zit_arkts_decorators_match_fork
- ArkTS component calls match fork → tests/contracts/arkts_calls.rs::zit_arkts_component_calls_match_fork
- ArkTS account app matches fork goldens → tests/contracts/arkts_golden.rs::zit_arkts_account_app_matches_fork_goldens
