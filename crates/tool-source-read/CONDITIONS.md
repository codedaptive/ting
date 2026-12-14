# tool-source-read

- bytes preserves the source service's exact bytes, including invalid UTF-8 → tests/read.rs::raw_source
- bytes propagates a missing source error → tests/read.rs::raw_source
- bytes reads the complete raw file for a source over the indexing limit → tests/read.rs::large_file
- on_disk admits a regular file and uses the canonical root for its key → tests/read.rs::raw_source
- on_disk rejects a missing path, a directory or an unrepresentable key → tests/read.rs::refusals
- on_disk rejects lexical and symbolic escapes → tests/read.rs::refusals
