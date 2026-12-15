# RecordingBuilder

- Default has no index and no recorded requests → tests/recording.rs::requests
- asked returns an independent, ordered snapshot → tests/recording.rs::requests
- Only the default folder sees the configured outcome → tests/recording.rs::requests
- Stop clears availability and ignores subsequent releases and stops → tests/recording.rs::stopped
- With holds required, sync fails before ensure and after release → tests/recording.rs::holds_control_sync
- A successful hold exposes freshness and permits sync → tests/recording.rs::holds_control_sync
- A named release records its folder without dropping a default hold → tests/recording.rs::releases_are_scoped_to_the_requested_folder
- A default release clears the hold and a stopped builder records no release → tests/recording.rs::releases_are_scoped_to_the_requested_folder
