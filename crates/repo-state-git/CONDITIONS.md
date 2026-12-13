# Worktree listing and selection

- list_git_worktrees keeps both heads from a missing child: tests/listing.rs::listing_from_a_missing_subdirectory_keeps_both_heads
- list_git_worktrees outside → none: tests/listing.rs::listing_from_a_missing_subdirectory_keeps_both_heads
- list_worktrees_of_common_dir accepts the store: tests/listing.rs::the_common_directory_must_be_its_own_store
- list_worktrees_of_common_dir rejects a nested directory: tests/listing.rs::the_common_directory_must_be_its_own_store
- pick_nearest_indexed_sibling minimizes distance: tests/siblings.rs::picks_the_indexed_sibling_fewest_commits_away
- unindexed nearer tree is skipped: tests/siblings.rs::picks_the_indexed_sibling_fewest_commits_away
- unknown distance sorts last: tests/siblings.rs::an_unknown_distance_sorts_last_and_ties_go_to_the_path
- equal distances use path order: tests/siblings.rs::an_unknown_distance_sorts_last_and_ties_go_to_the_path
- all distances unknown → first path: tests/siblings.rs::an_unknown_distance_sorts_last_and_ties_go_to_the_path
- own tree is excluded: tests/siblings.rs::never_itself_and_none_without_an_indexed_sibling
- no indexed sibling → none: tests/siblings.rs::never_itself_and_none_without_an_indexed_sibling
- unknown own commit → first indexed path: tests/siblings.rs::never_itself_and_none_without_an_indexed_sibling
- list_git_worktrees preserves the missing head of a prunable checkout: tests/listing.rs::a_prunable_checkout_retains_its_path_without_a_head
- a prunable checkout retains its listed path: tests/listing.rs::a_prunable_checkout_retains_its_path_without_a_head
- list_git_worktrees returns no list when the client fails: tests/listing.rs::missing_and_empty_listings_are_distinct
- list_worktrees_of_common_dir rejects an unavailable store: tests/listing.rs::missing_and_empty_listings_are_distinct
- list_worktrees_of_common_dir rejects a failed listing of a verified store: tests/listing.rs::missing_and_empty_listings_are_distinct
- a verified store with no checkouts returns an empty listing: tests/listing.rs::missing_and_empty_listings_are_distinct
