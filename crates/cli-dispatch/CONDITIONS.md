# cli-dispatch

- run dispatches help uninit as uninit --help: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run strips exact color flags before index and sync: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run preserves a maintenance error and a nonzero status: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run rejects an empty command line: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run rejects unknown commands and options: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run routes help stats without reading the log: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run passes the requested period to the host savings reader: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
- run rejects malformed stats durations before reading: tests/cases/maintenance.rs::maintenance_receives_only_its_own_arguments_and_returns_its_status
