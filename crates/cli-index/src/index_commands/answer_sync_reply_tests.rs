// codechi:test zut
use super::answer_sync_reply::answer_sync_reply;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::server_host::control::ProjectSyncReply;
use std::path::Path;

#[test]
fn zut_a_sync_during_a_queued_or_running_build_prints_the_building_note_and_exits_0() {
    let note = "Ting is building the index for /repo. It is not ready yet; use your built-in tools (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large repository takes minutes to build.";
    for (queue_place, quiet, printed) in [
        (Some(2), false, format!("{note} Its build is queued: 2 jobs wait ahead of it.\n")),
        (Some(1), false, format!("{note} Its build is queued: 1 job waits ahead of it.\n")),
        (None, false, format!("{note}\n")),
        (Some(2), true, String::new()),
    ] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let options = IndexOptions { quiet, ..IndexOptions::default() };
        let reply = ProjectSyncReply::Building { queue_place };
        let code = answer_sync_reply(Path::new("/repo"), &reply, &options, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!((code, String::from_utf8(out).unwrap(), err.is_empty()), (0, printed, true), "{queue_place:?} {quiet}");
    }
}
