# Search fixtures

- An indexed corpus answers from its actual token lists until discarded → tests/contracts.rs::postings
- Vocabulary writes split names, deduplicate pairs and respect the page cursor → tests/contracts.rs::vocabulary
- Replacing or deleting a file keeps its old vocabulary until pruning → tests/contracts.rs::retired
