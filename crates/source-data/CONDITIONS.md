# Source values

- ScanConfig defaults to empty patterns and overrides with the standard index folder → tests/values.rs::defaults
- ScanSkipStats starts with no extension counts or skipped paths → tests/values.rs::defaults
- IndexAnswer displays a distinct explanation for every outcome → tests/values.rs::answers
- ParsedConfig starts with the default scan and empty ranking patterns → tests/values.rs::snapshot_and_paths
- UniquePaths starts empty → tests/values.rs::snapshot_and_paths
- UniquePaths::insert preserves first occurrence order and case → tests/values.rs::snapshot_and_paths
- UniquePaths::insert stores empty strings and duplicates once → tests/values.rs::snapshot_and_paths
