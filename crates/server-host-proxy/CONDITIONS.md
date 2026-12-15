# server-host-proxy

- Serialises with the forks keys and parses back as peers → tests/contracts/hello.rs::serialises_with_the_forks_keys_and_parses_back_as_peers
- A line without the marker or a pid is not a hello → tests/contracts/parse.rs::a_line_without_the_marker_or_a_pid_is_not_a_hello
- Keeps well shaped fields and drops the rest → tests/contracts/parse.rs::keeps_well_shaped_fields_and_drops_the_rest
- Only numeric control one without a launch directory marks a control client → tests/contracts/parse.rs::only_numeric_control_one_without_a_launch_directory_marks_a_control_client
- A client key and explicit switch survive the hello → tests/contracts/parse.rs::savings
- Non-string keys and non-boolean switches are ignored → tests/contracts/parse.rs::savings
