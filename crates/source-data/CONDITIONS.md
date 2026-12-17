# Source values

- ScanSkipStats starts with no extension counts or skipped paths → tests/values.rs::defaults
- IndexAnswer displays a distinct explanation for every outcome → tests/values.rs::answers
- UniquePaths starts empty → tests/values.rs::snapshot_and_paths
- UniquePaths::insert preserves first occurrence order and case → tests/values.rs::snapshot_and_paths
- UniquePaths::insert stores empty strings and duplicates once → tests/values.rs::snapshot_and_paths
