# MemorySource

The shared trait conditions are in ../source-api/CONDITIONS.md.

- insert stores bytes at distinct paths → tests/contract.rs::reads
- insert preserves the supplied timestamp → tests/contract.rs::replace_file
- insert replaces bytes and timestamp at an existing path → tests/contract.rs::replace_file
- inserted settings are visible only under their own root → tests/contract.rs::settings
- inserted markers determine the language of neighboring files → tests/contract.rs::languages
- inserted paths form a tree for discovery → tests/contract.rs::discovery
- inserted files and their ancestors can be queried for membership → tests/contract.rs::scope
- inserted ignore files inform reusable matchers → tests/contract.rs::ignores
- inserted .git/HEAD entries mark embedded repositories → tests/contract.rs::repositories
- settings edits are visible to subsequent reads → tests/contract.rs::edit_settings
- in-memory suggestions stop at 100 repositories → tests/contract.rs::suggestion_limit
- inserted nested rules affect their subtree and invalid rule files have no effect → tests/contract.rs::rules
- track keeps a path in the Git listing despite a nested ignore rule → tests/contract.rs::git_tree
- track leaves root exclusions in force → tests/contract.rs::git_tree
- symlink resolves file targets for reads and discovery → tests/contract.rs::links
- symlink leaves missing targets unreadable and outside discovery → tests/contract.rs::links
- A cycle fails the read while a dangling link remains missing → tests/contract.rs::cyclic_links_fail
- A NUL in a path fails before lookup → tests/contract.rs::invalid_spelling
- overwrite updates the bytes, size and timestamp seen through a shared reader → tests/overwrite.rs::open_tree_observes_edits_through_links
- overwrite follows a link without replacing it → tests/overwrite.rs::open_tree_observes_edits_through_links
- overwrite rejects a directory → tests/overwrite.rs::edits_require_an_existing_file
- overwrite rejects a missing file without creating it → tests/overwrite.rs::edits_require_an_existing_file
- overwrite rejects a NUL in the path → tests/overwrite.rs::edits_require_an_existing_file
- overwrite reports a link cycle → tests/overwrite.rs::edits_require_an_existing_file
- A linked root resolves to the same tree and reads its children → tests/overwrite.rs::linked_roots_and_removals
- A link in an intermediate directory cannot escape the real root → tests/overwrite.rs::linked_roots_and_removals
- remove deletes a file or link and preserves the link target → tests/overwrite.rs::linked_roots_and_removals
- remove returns false for a directory or absent entry → tests/overwrite.rs::linked_roots_and_removals
