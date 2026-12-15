# InstallSystem

The process adapter and the in-memory installer run the same checks in their installation service tests.

- pick_http_port on an unused record chooses a nonzero port: src/lib.rs::contract
- pick_http_port on the same record returns its recorded port: src/lib.rs::contract
- stop_server on a state directory with no running server returns None: src/lib.rs::contract
- run passes arguments in order and preserves the newline on stdout: src/lib.rs::contract
- run on unsuccessful exit returns an error naming the command: src/lib.rs::contract
