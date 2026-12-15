# CLI request stand-ins

- no_contact rejects a normal command → tests/requests.rs::local_commands_cannot_contact_the_server
- no_contact rejects a quiet command → tests/requests.rs::local_commands_cannot_contact_the_server
- no_contact rejects a tool request → tests/requests.rs::local_commands_cannot_contact_the_server
- no_contact rejects a rebuild probe → tests/requests.rs::local_commands_cannot_contact_the_server
- empty passes the blocked state directory contract → tests/requests.rs::blocked_state_directory
- An available state directory without an index refuses either command mode as uninitialized → tests/requests.rs::blocked_state_directory
- An available state directory without an index refuses a tool call as uninitialized → tests/requests.rs::blocked_state_directory
