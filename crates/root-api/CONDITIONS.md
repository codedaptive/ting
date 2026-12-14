# RootProbe

The same suite runs against DiskRoots and MemoryRoots.

- canonical keeps a missing suffix below a real directory → src/contracts.rs::roots
- common_dir agrees for linked checkouts → src/contracts.rs::roots
- common_dir distinguishes a nested checkout → src/contracts.rs::roots
- common_dir returns None outside Git → src/contracts.rs::roots
- worktree identifies the actual checkout for missing paths and linked roots → src/contracts.rs::roots
- worktree returns None outside Git → src/contracts.rs::roots
- marker_root finds the checkout above a missing path → src/contracts.rs::roots
- marker_root returns None without a marker → src/contracts.rs::roots
- not_nested accepts a linked checkout → src/contracts.rs::roots
- not_nested rejects a different repository and an unknown checkout → src/contracts.rs::roots
- initialized finds the named schema in its own directory → src/contracts.rs::roots
- initialized refuses a different directory or folder → src/contracts.rs::roots
