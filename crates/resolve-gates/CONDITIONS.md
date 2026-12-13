# Conditions

- A function ref is a references edge marked fn ref: tests/metadata.rs::a_function_ref_is_a_references_edge_marked_fn_ref
- The strategys edge kind overrides the references own and keeps it in ref kind: tests/metadata.rs::the_strategys_edge_kind_overrides_the_references_own_and_keeps_it_in_ref_kind
- Also targets fan out with their own metadata: tests/metadata.rs::also_targets_fan_out_with_their_own_metadata
- An edge runs from the reference at its position with the confidence: tests/promotions.rs::an_edge_runs_from_the_reference_at_its_position_with_the_confidence
- A call to a class struct or union becomes instantiates: tests/promotions.rs::a_call_to_a_class_struct_or_union_becomes_instantiates
- Extends becomes implements when a non interface targets an interface: tests/promotions.rs::extends_becomes_implements_when_a_non_interface_targets_an_interface
- A go call to a type is a reference: tests/promotions.rs::a_go_call_to_a_type_is_a_reference
- A bare pascal call to a type is a typecast reference but a dotted one is not: tests/promotions.rs::a_bare_pascal_call_to_a_type_is_a_typecast_reference_but_a_dotted_one_is_not
