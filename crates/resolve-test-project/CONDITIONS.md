# resolve-test-project

- TempProject::new gives repeated labels separate absolute roots → tests/project.rs::roots_are_isolated_and_removed_with_their_index
- The graph factory receives an index path outside root() → tests/project.rs::roots_are_isolated_and_removed_with_their_index
- write creates missing parents → tests/project.rs::roots_are_isolated_and_removed_with_their_index
- write replaces a file without changing another root → tests/project.rs::roots_are_isolated_and_removed_with_their_index
- Drop removes that project and index only → tests/project.rs::roots_are_isolated_and_removed_with_their_index
- call_project with size zero still supplies both files and helper nodes → tests/project.rs::calls_and_files_form_one_batch_per_path
- Positive size supplies one helper call and one missing call per line per file → tests/project.rs::calls_and_files_form_one_batch_per_path
- A refused batch aborts call_project and removes its directory → tests/project.rs::a_failed_batch_stops_the_fixture_and_removes_the_project
