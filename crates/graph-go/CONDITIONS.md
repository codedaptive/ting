# Go package lookup

- GoPackageReader::new roots lookups at the given project: tests/packages.rs::reads_each_files_clause_and_declares_nothing_outside_the_root
- package_of reads the clause even when it differs from the directory: tests/packages.rs::reads_each_files_clause_and_declares_nothing_outside_the_root
- package_of returns no package for unreadable files or absent clauses: tests/packages.rs::reads_each_files_clause_and_declares_nothing_outside_the_root
- package_of rejects absolute paths and parent traversal: tests/packages.rs::reads_each_files_clause_and_declares_nothing_outside_the_root
- package_of rejects symlinks escaping the root: tests/packages.rs::a_symlink_out_of_the_root_declares_nothing
- package_of keeps its first answer after a file changes: tests/packages.rs::reads_each_files_clause_and_declares_nothing_outside_the_root
- package_of reads only the first 8192 bytes: tests/packages.rs::bounded_header
- package_of caches misses independently for each reader: tests/packages.rs::bounded_header
