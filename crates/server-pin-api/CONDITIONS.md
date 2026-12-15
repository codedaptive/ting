# Pin services

- list_pinned returns the registered root → src/contracts.rs::pins
- A missing root reports a gone directory → src/contracts.rs::pins
- An indexed directory has no skip reason → src/contracts.rs::pins
- is_open is false before the first hold → src/contracts.rs::pins
- Opening an indexed pin holds only that root → src/contracts.rs::pins
- log accepts a single line after opening → src/contracts.rs::pins
