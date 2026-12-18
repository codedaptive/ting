// codechi:test zut
use super::queued_building_note;
use std::path::Path;

#[test]
fn queued_building_note_names_the_jobs_ahead() {
    for (ahead, ending) in [
        (0, "Its build is queued: 0 jobs wait ahead of it."),
        (1, "Its build is queued: 1 job waits ahead of it."),
        (3, "Its build is queued: 3 jobs wait ahead of it."),
    ] {
        let note = queued_building_note(Path::new("/repo"), ahead);
        assert!(note.starts_with("Ting is building the index for /repo."));
        assert!(note.ends_with(ending));
    }
}
