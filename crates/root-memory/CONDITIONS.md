# In-memory checkout observations

- Checkout identities and indexes satisfy the [root contract](../root-api/CONDITIONS.md) → tests/roots.rs::observations
- An alias resolves the same checkout and index while preserving a missing suffix → tests/roots.rs::observations
- An unidentified marker cannot authorize an ancestor → tests/roots.rs::observations
