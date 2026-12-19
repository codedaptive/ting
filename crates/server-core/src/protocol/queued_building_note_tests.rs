// codechi:test zut
use super::{queued_building_note, QueuedPlace};
use std::path::Path;

#[test]
fn queued_building_note_names_the_jobs_ahead() {
    for (jobs_ahead, cold_builds_ahead, ending) in [
        (0, 0, "Its build is queued: 0 jobs wait ahead of it."),
        (1, 0, "Its build is queued: 1 job waits ahead of it."),
        (3, 0, "Its build is queued: 3 jobs wait ahead of it."),
        (0, 1, "Its build is queued: 0 jobs wait ahead of it, and 1 cold build waits for a build slot ahead of it."),
        (1, 2, "Its build is queued: 1 job waits ahead of it, and 2 cold builds wait for a build slot ahead of it."),
    ] {
        let note = queued_building_note(Path::new("/repo"), &QueuedPlace { jobs_ahead, cold_builds_ahead });
        assert!(note.starts_with("Ting is building the index for /repo."));
        assert!(note.ends_with(ending));
    }
}
