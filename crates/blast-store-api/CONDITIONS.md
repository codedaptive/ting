# BlastStore

- A missing file node gives None → src/contracts.rs::blast_store
- File lookup returns the indexed file → src/contracts.rs::blast_store
- Spans starting at 2 precede spans starting at 10 → src/contracts.rs::blast_store
- Longer spans at the same start precede shorter spans → src/contracts.rs::blast_store
- Equal spans sort by id → src/contracts.rs::blast_store
- A disjoint interval has no symbols → src/contracts.rs::blast_store
- Unknown ids drop out → src/contracts.rs::blast_store
- Both definite and questionable calls retain their flags → src/contracts.rs::blast_store
- Unrequested edge kinds are filtered out → src/contracts.rs::blast_store
- An empty filter reads no edges → src/contracts.rs::blast_store
- Degrees include edges from absent sources → src/contracts.rs::blast_store
- Source paths skip missing nodes → src/contracts.rs::blast_store
