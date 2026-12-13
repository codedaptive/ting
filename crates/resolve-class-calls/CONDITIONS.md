# Conditions

- reachable_classes includes a matching visible owner: tests/classes.rs::own_method_wins_and_wrong_owners_are_ignored
- find_own_method skips a namesake on a different class: tests/classes.rs::own_method_wins_and_wrong_owners_are_ignored
- class_strategy_method gives the class its own method first: tests/classes.rs::own_method_wins_and_wrong_owners_are_ignored
- class_strategy_method returns no target for a missing name: tests/classes.rs::own_method_wins_and_wrong_owners_are_ignored
- inherited_class_method handles an empty starting set or no parents: tests/classes.rs::own_method_wins_and_wrong_owners_are_ignored
- reachable_classes excludes an inaccessible owner: tests/classes.rs::inheritance_follows_visible_edges_and_stops_at_five
- inherited_class_method skips cycles and includes the fifth level: tests/classes.rs::inheritance_follows_visible_edges_and_stops_at_five
- inherited_class_method stops before the sixth level: tests/classes.rs::inheritance_follows_visible_edges_and_stops_at_five
- class_strategy_method walks the parents after a direct miss: tests/classes.rs::inheritance_follows_visible_edges_and_stops_at_five
- is_vue_component_method matches the component file stem only: tests/classes.rs::component_methods_and_prototype_assignments_need_source_evidence
- is_react_lifecycle_method requires an enclosing component class: tests/classes.rs::component_methods_and_prototype_assignments_need_source_evidence
- is_react_lifecycle_method accepts an inherited PureComponent lifecycle method: tests/classes.rs::component_methods_and_prototype_assignments_need_source_evidence
- js_file_assigns_member returns false without a file: tests/classes.rs::component_methods_and_prototype_assignments_need_source_evidence
- js_file_assigns_member recognizes async prototype functions and requires the full name: tests/classes.rs::component_methods_and_prototype_assignments_need_source_evidence
