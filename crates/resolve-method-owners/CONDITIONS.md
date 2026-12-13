# Conditions

- is_undeclared_type_name ignores lowercase names: tests/owners.rs::only_types_in_the_same_family_declare_a_name
- is_undeclared_type_name flags missing types and foreign families: tests/owners.rs::only_types_in_the_same_family_declare_a_name
- is_undeclared_type_name accepts a same-family class: tests/owners.rs::only_types_in_the_same_family_declare_a_name
- declared_supertypes returns no names without source: tests/owners.rs::only_types_in_the_same_family_declare_a_name
- declared_supertypes preserves named parents in source order: tests/owners.rs::only_types_in_the_same_family_declare_a_name
