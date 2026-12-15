# Conditions

- circular base chain → refuse opening: tests/reading.rs::a_loop_in_recorded_bases_is_refused_before_recursion_exhausts_the_stack
- missing base in selected folder → never use a different folder: tests/reading.rs::opening_a_base_never_falls_back_to_another_folders_index
