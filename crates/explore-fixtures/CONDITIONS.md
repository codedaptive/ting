# Explore fixtures

- Empty and non-ASCII sources match the index and are removed when the tree is dropped → tests/contracts.rs::source_and_index_agree_for_the_lifetime_of_the_handle
- Empty, absolute and parent paths are refused before writing → tests/contracts.rs::source_paths_must_be_relative_and_inside_the_tree
- The batch contains exactly the supplied definition and its file record → tests/contracts.rs::source_and_index_agree_for_the_lifetime_of_the_handle
