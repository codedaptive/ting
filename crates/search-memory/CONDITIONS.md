# In-memory search

- MemorySearch uses its own ordered definitions for filtered, limited and context searches → tests/reads.rs::reads

The method conditions live in [search-api](../search-api/CONDITIONS.md).

- with_sidecar indexes text from the live definitions → tests/reads.rs::indexed
- with_tokens retains the supplied project vocabulary → tests/reads.rs::indexed
- new leaves the sidecar absent → tests/reads.rs::reads
- A failed context search preserves its diagnostic without hiding exact matches → tests/reads.rs::failed_context_search
