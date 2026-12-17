// codechi:test rit
mod integration {
    use super::super::rebuild_over_finished_index::rebuild_over_finished_index;
    use ::shared::test_repo::TempDir;
    use ::store::location::DEFAULT_INDEX_DIR;

    #[test]
    fn zit_the_rebuild_warning_reads_the_lock_in_the_folder_asked_about() {
        let custom = Some(".custom");
        let default = Some(DEFAULT_INDEX_DIR);
        for (case, held_in, index, asked, expected) in [
            ("custom held, custom asked", custom, Some(true), custom, true),
            ("custom held, default asked", custom, Some(true), None, false),
            ("default held, default asked", default, Some(true), None, true),
            ("default held, custom asked", default, Some(true), custom, false),
            ("first build", custom, Some(false), custom, false),
            ("no index", custom, None, custom, false),
            ("no lock, default asked", None, None, None, false),
            ("no lock, custom asked", None, None, custom, false),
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
            assert_eq!(rebuild_over_finished_index(&tmp.path, asked), expected, "{case}");
        }
    }
}
