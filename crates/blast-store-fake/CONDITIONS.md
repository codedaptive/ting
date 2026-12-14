# Blast graph fixture

The six queries follow [the blast contract](../blast-store-api/CONDITIONS.md).

- Graph queries derive their answers from the supplied rows → tests/contract.rs::fake_satisfies_blast_contract
- Injected file failures affect only overlapping-symbol reads → tests/contract.rs::file_failure_is_scoped_to_symbol_reads
- node preserves the location and kind and uses the id as its name → tests/contract.rs::row_keeps_location_and_uses_id_as_name
