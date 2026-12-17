// codechi:test rit
//! The rebuild warning (`codegraph.ts:393-398`): written on stderr only while another live process holds the
//! rebuild lock over a finished index in the data folder asked about, its glyph alone painted.
#![cfg(unix)]

use super::warn_rebuild_in_progress;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS};
use ::shared::test_support::TempDir;

const PLAIN: &str = "⚠ An index rebuild (";
const PAINTED: &str = "\x1b[33m⚠\x1b[0m An index rebuild (";
const TAIL: &str = " index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n";

mod integration {
    use super::*;

    #[test]
    fn zit_the_rebuild_warning_reads_the_lock_in_the_folder_asked_about() {
        let painted = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
        // (case, folder holding pid 1's rebuild lock, the index in that folder (None: no index; Some(finished): one
        // index job begun, and finished when true), folder asked about, glyphs, the line's start: None for no line)
        type Row<'a> = (&'a str, Option<&'a str>, Option<bool>, Option<&'a str>, &'a Glyphs, Option<&'a str>);
        let rows: [Row; 9] = [
            ("custom held, custom asked", Some(".custom"), Some(true), Some(".custom"), &UNICODE_GLYPHS, Some(PLAIN)),
            ("custom held, custom asked, color", Some(".custom"), Some(true), Some(".custom"), &painted, Some(PAINTED)),
            ("custom held, default asked", Some(".custom"), Some(true), None, &UNICODE_GLYPHS, None),
            ("default held, default asked", Some(::store::location::DEFAULT_INDEX_DIR), Some(true), None, &UNICODE_GLYPHS, Some(PLAIN)),
            ("default held, custom asked", Some(::store::location::DEFAULT_INDEX_DIR), Some(true), Some(".custom"), &UNICODE_GLYPHS, None),
            ("custom held over a begun job, none finished (a first build), custom asked", Some(".custom"), Some(false), Some(".custom"), &UNICODE_GLYPHS, None),
            ("custom held, no index, custom asked", Some(".custom"), None, Some(".custom"), &UNICODE_GLYPHS, None),
            ("no lock, default asked", None, None, None, &UNICODE_GLYPHS, None),
            ("no lock, custom asked", None, None, Some(".custom"), &UNICODE_GLYPHS, None),
        ];
        for (case, held_in, index, asked, glyphs, start) in rows {
            let tmp = TempDir::new("nav-warn-rebuild");
            if let Some(dir) = held_in {
                std::fs::create_dir_all(tmp.path.join(dir)).unwrap();
                if let Some(finished) = index {
                    let writer = ::store::Store::open_writer(&::store::location::database_path_in(&tmp.path, Some(dir))).unwrap();
                    writer.begin_index_job(1_000).unwrap();
                    if finished {
                        writer.finish_index_job(&::store::StoreBatch::default(), &[], 1_000).unwrap();
                    }
                    writer.close().unwrap();
                }
                // pid 1 is alive and never this process, so the lock is another process's.
                std::fs::write(tmp.path.join(dir).join("rebuild.pid"), r#"{"pid":1,"mode":"rebuild"}"#).unwrap();
            }
            let mut err = Vec::new();
            warn_rebuild_in_progress(&tmp.path, asked, glyphs, &mut err).unwrap();
            let written = String::from_utf8(err).unwrap();
            match start {
                None => assert_eq!(written, "", "{case}"),
                Some(start) => assert!(written.starts_with(start) && written.ends_with(TAIL), "{case}: {written:?}"),
            }
        }
    }
}
