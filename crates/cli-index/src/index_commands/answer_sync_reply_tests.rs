// codechi:test zut
use super::answer_sync_reply::answer_sync_reply;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::server_core::protocol::QueuedPlace;
use ::server_host::control::WriteAnswer;
use std::path::Path;

#[test]
fn zut_a_sync_during_a_queued_or_running_build_prints_the_building_note_and_exits_0() {
    let note = "Ting is building the index for /repo. It is not ready yet; use your built-in tools (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large repository takes minutes to build.";
    let place = |jobs_ahead, cold_builds_ahead| Some(QueuedPlace { jobs_ahead, cold_builds_ahead });
    for (queue_place, quiet, printed) in [
        (place(2, 0), false, format!("{note} Its build is queued: 2 jobs wait ahead of it.\n")),
        (place(1, 0), false, format!("{note} Its build is queued: 1 job waits ahead of it.\n")),
        (place(1, 2), false, format!("{note} Its build is queued: 1 job waits ahead of it, and 2 cold builds wait for a build slot ahead of it.\n")),
        (None, false, format!("{note}\n")),
        (place(2, 0), true, String::new()),
    ] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let options = IndexOptions { quiet, ..IndexOptions::default() };
        let reply = WriteAnswer::Building(queue_place);
        let code = answer_sync_reply(Path::new("/repo"), &reply, &options, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!((code, String::from_utf8(out).unwrap(), err.is_empty()), (0, printed, true), "{queue_place:?} {quiet}");
    }
}

#[test]
fn zut_a_sync_past_the_lineage_ceiling_prints_the_guidance_on_stdout_and_exits_1() {
    for quiet in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let options = IndexOptions { quiet, ..IndexOptions::default() };
        let reply = WriteAnswer::Guidance("/repo has 9 lineage levels".to_string());
        let code = answer_sync_reply(Path::new("/repo"), &reply, &options, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        let printed = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(printed, (1, "/repo has 9 lineage levels\n".to_string(), String::new()), "{quiet}");
    }
}
