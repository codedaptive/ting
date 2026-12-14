# Node process table contract

The suite in `src/contract.mjs` runs through `check_process_table` for both the OS adapter
(`tessera-parity/tests/process_table.rs::process_lifetime`) and the in-memory table
(`parity-process-fake/tests/process.rs::process_lifetime`).

- A live PID answers signal zero without terminating → process_lifetime
- A live PID has a C-locale ps row with the caller's UID and live state → process_lifetime
- SIGTERM reaches the named live process → process_lifetime
- SIGKILL reaches the named live process → process_lifetime
- Probing an exited PID reports ESRCH from kill → process_lifetime
- Reading an exited PID fails with child status 1 → process_lifetime
