# Conditions

- Language configurations parse their own sample and agree on hook answers across encodings: tests/language.rs::probe_grammars
- `memory_walk` — uses the supplied text, layer, owners and token during the walker contract: tests/language.rs::memory_walker_contract
- `memory_walk` — hook assignments retain their requested language and file path: tests/language.rs::probe_grammars
