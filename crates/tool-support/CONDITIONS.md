# tool-support

Project constructors and fixtures are available only with the test-support feature.
The production tool signatures are checked where they are registered.

- A status call reads the supplied handle even when disk contains a different project → ../cli-registry/tests/cases/project_failures.rs::status_reads_the_table_handle_even_when_the_disk_index_differs
