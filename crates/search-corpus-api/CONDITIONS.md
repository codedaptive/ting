# CorpusRead

- Empty phrases have no candidates → src/contracts.rs::corpus
- Absent terms have no candidates → src/contracts.rs::corpus
- All terms must occur and only the last may expand → src/contracts.rs::corpus
- Exact phrases exclude longer words → src/contracts.rs::corpus
- Matching ids are distinct and sorted with base and delta counts → src/contracts.rs::corpus
- Corpus totals count live rows and repeated terms across columns → src/contracts.rs::corpus
- A discarded corpus refuses phrase reads → src/contracts.rs::corpus
- A discarded corpus refuses totals → src/contracts.rs::corpus
