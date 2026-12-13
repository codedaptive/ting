# Conditions

- LocalNames follows the common language contract: tests/language.rs::language_contract
- call preserves the requested language and spelling for the lookup: tests/graph.rs::lookup_needs_a_unique_target_of_the_registered_language
- Leading dots ignore foreign targets and return the one local match: tests/graph.rs::lookup_needs_a_unique_target_of_the_registered_language
- Trailing bangs own ambiguous methods without choosing between them: tests/graph.rs::lookup_needs_a_unique_target_of_the_registered_language
- Scope returns only same-file matches of the registered language: tests/graph.rs::lookup_needs_a_unique_target_of_the_registered_language
- graph_node places a method in the requested language and file: tests/graph.rs::lookup_needs_a_unique_target_of_the_registered_language
- Local names exclude other files: tests/graph.rs::local_rules_use_files_lines_and_abstract_declarations
- Earlier lines precede later declarations: tests/graph.rs::local_rules_use_files_lines_and_abstract_declarations
- Fuzzy matching excludes abstract declarations: tests/graph.rs::local_rules_use_files_lines_and_abstract_declarations
- Private declarations cannot be imported: tests/graph.rs::local_rules_use_files_lines_and_abstract_declarations
- Private winners can only be named in their own file: tests/graph.rs::local_rules_use_files_lines_and_abstract_declarations
- Conformances are the unresolved supertype names recorded for the owner: tests/graph.rs::method_lookup_uses_the_graph
- Known types admit concrete methods only: tests/graph.rs::method_lookup_uses_the_graph
