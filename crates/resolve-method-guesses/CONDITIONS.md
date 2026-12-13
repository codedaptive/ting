# Conditions

- class_receiver_strategy gives a declared method 0.85 without a name guess: tests/guesses.rs::declared_class_precedes_capitalization_and_lone_method
- receiver_name_guesses prefers the declared class: tests/guesses.rs::declared_class_precedes_capitalization_and_lone_method
- receiver_name_guesses stops at an unknown external type: tests/guesses.rs::declared_class_precedes_capitalization_and_lone_method
- capitalized_receiver_strategy skips unchanged names: tests/guesses.rs::declared_class_precedes_capitalization_and_lone_method
- capitalized_receiver_strategy flags the instance guess at 0.8: tests/guesses.rs::declared_class_precedes_capitalization_and_lone_method
- method_name_strategy returns no target for a missing method: tests/guesses.rs::declared_class_precedes_capitalization_and_lone_method
- method_name_strategy gives one accessible method a 0.7 name guess: tests/guesses.rs::method_guesses_exclude_recursion_and_inaccessible_methods
- method_name_strategy rejects a foreign receiver loop: tests/guesses.rs::method_guesses_exclude_recursion_and_inaccessible_methods
- method_name_strategy excludes hidden candidates: tests/guesses.rs::method_guesses_exclude_recursion_and_inaccessible_methods
- capitalized_receiver_strategy accepts an empty receiver without a guess: tests/guesses.rs::method_guesses_exclude_recursion_and_inaccessible_methods
