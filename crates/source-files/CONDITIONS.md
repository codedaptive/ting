# DiskSource

The shared trait conditions live in ../source-api/CONDITIONS.md.
Each disk operation is tested in its owning source-files-* package.

- DiskSource uses real file metadata and bounded reads → tests/contract.rs::reads
- DiskSource uses the project's settings files → tests/contract.rs::settings
- DiskSource checks theme markers on disk → tests/contract.rs::languages
- DiskSource walks a real project tree → tests/contract.rs::discovery
- DiskSource reports membership in the project on disk → tests/contract.rs::scope
- DiskSource reads project and repository ignore rules → tests/contract.rs::ignores
- DiskSource discovers real nested repositories → tests/contract.rs::repositories
- DiskSource updates the settings file and invalidates cached reads → tests/contract.rs::edit_settings
- disk suggestions stop at 100 repositories → tests/contract.rs::suggestion_limit
