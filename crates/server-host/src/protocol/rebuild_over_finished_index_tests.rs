// codechi:test zit
mod integration {
    use super::super::rebuild_over_finished_index::rebuild_over_finished_index;
    use ::shared::test_repo::TempDir;
    use ::store::location::{is_initialized_in, DEFAULT_INDEX_DIR};

    #[test]
    fn zit_the_rebuild_warning_reads_the_lock_in_the_folder_asked_about() {
        let custom = Some(".custom");
        let default = Some(DEFAULT_INDEX_DIR);
        for (case, held_in, index, called_built, asked, expected) in [
            ("custom held, custom asked", custom, Some(true), false, custom, true),
            ("custom held, default asked", custom, Some(true), false, None, false),
            ("default held, default asked", default, Some(true), false, None, true),
            ("default held, custom asked", default, Some(true), false, custom, false),
            ("first build", custom, Some(false), false, custom, false),
            ("no index", custom, None, false, custom, false),
            ("no ccting.db, own layer called built", custom, None, true, custom, true),
            ("no lock, default asked", None, None, false, None, false),
            ("no lock, custom asked", None, None, false, custom, false),
        ] {
            let tmp = TempDir::new("server-warn-rebuild");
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
                std::fs::write(tmp.path.join(dir).join("rebuild.pid"), format!(r#"{{"pid":{},"mode":"rebuild"}}"#, ::host_lock::lockfile::parent_pid())).unwrap();
            }
            let built = || called_built || is_initialized_in(&tmp.path, asked);
            assert_eq!(rebuild_over_finished_index(&tmp.path, asked, built), expected, "{case}");
        }
    }
}
