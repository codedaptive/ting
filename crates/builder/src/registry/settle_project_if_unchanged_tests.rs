// codechi:test rit
//! Tests of `settle_project_if_unchanged`: real record and layer files in a temp dir.

use super::root_string::root_string;
use super::store_layer::store_layer;
use super::write_hand_record::write_hand_record;
use super::{
    layer_path, parse_record, record_path, registry_dir, settle_project_if_unchanged, ProjectKind, ProjectLayer,
    RecordSettlement, RegisteredProject, SettleOutcome,
};
use repo_state::git::temp_dir;
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::Path;

mod integration {
    use super::*;

    /// The record `write_hand_record` writes with flags 0, spelled out by hand.
    fn hand_record(canonical: &str) -> RegisteredProject {
        RegisteredProject {
            root: canonical.to_string(),
            common_dir: Some("/repo.git".into()),
            flags: 0,
            registered_at: "2001-02-03T04:05:06Z".into(),
            seed_nonce: Some("seed-a".into()),
        }
    }

    fn garbage_record(tree: &Path) {
        fs::create_dir_all(registry_dir(tree)).unwrap();
        fs::write(record_path(tree, &root_string(tree)), "not a record\n").unwrap();
    }

    struct Row {
        name: &'static str,
        setup: fn(&Path),
        flags: u32,
        decision: io::Result<RecordSettlement>,
        want: Option<SettleOutcome>,
        called: bool,
        /// The record read back afterwards: None when none parses, else the hand record with this common dir.
        record_after: Option<Option<&'static str>>,
        /// Whether a file is at the record path afterwards.
        file_after: bool,
        layer_after: bool,
    }

    #[test]
    fn zit_settle_project_if_unchanged_outcomes() {
        let hand = |tree: &Path| {
            write_hand_record(tree, tree, 0);
        };
        let none = |_: &Path| {};
        let kept = Some(Some("/repo.git"));
        let rows = vec![
            Row {
                name: "unchanged, keep",
                setup: hand,
                flags: 0,
                decision: Ok(RecordSettlement::Keep),
                want: Some(SettleOutcome::Kept),
                called: true,
                record_after: kept,
                file_after: true,
                layer_after: true,
            },
            Row {
                name: "unchanged, update",
                setup: hand,
                flags: 0,
                decision: Ok(RecordSettlement::UpdateCommonDir("/new.git".into())),
                want: Some(SettleOutcome::Updated),
                called: true,
                record_after: Some(Some("/new.git")),
                file_after: true,
                layer_after: true,
            },
            Row {
                name: "unchanged, remove",
                setup: hand,
                flags: 0,
                decision: Ok(RecordSettlement::Remove),
                want: Some(SettleOutcome::Removed),
                called: true,
                record_after: None,
                file_after: false,
                layer_after: false,
            },
            Row {
                name: "record differs",
                setup: hand,
                flags: 1,
                decision: Ok(RecordSettlement::Remove),
                want: Some(SettleOutcome::Changed),
                called: false,
                record_after: kept,
                file_after: true,
                layer_after: true,
            },
            Row {
                name: "record does not parse",
                setup: garbage_record,
                flags: 0,
                decision: Ok(RecordSettlement::Remove),
                want: Some(SettleOutcome::Changed),
                called: false,
                record_after: None,
                file_after: true,
                layer_after: true,
            },
            Row {
                name: "no record",
                setup: none,
                flags: 0,
                decision: Ok(RecordSettlement::Remove),
                want: Some(SettleOutcome::Gone),
                called: false,
                record_after: None,
                file_after: false,
                layer_after: true,
            },
            Row {
                name: "decide fails",
                setup: hand,
                flags: 0,
                decision: Err(io::Error::other("decide failed")),
                want: None,
                called: true,
                record_after: kept,
                file_after: true,
                layer_after: true,
            },
        ];
        let mut failed = Vec::new();
        for (index, row) in rows.into_iter().enumerate() {
            let tree = temp_dir(&format!("registry-settle-{index}"));
            let canonical = root_string(&tree);
            (row.setup)(&tree);
            let layer = ProjectLayer { root: canonical.clone(), kind: ProjectKind::Index, base: "/base".into() };
            store_layer(&tree, &canonical, Some(&layer)).unwrap();
            let expected = RegisteredProject { flags: row.flags, ..hand_record(&canonical) };
            let called = Cell::new(false);
            let decision = row.decision;
            let got = settle_project_if_unchanged(&tree, &expected, || {
                called.set(true);
                decision
            });
            let file = record_path(&tree, &canonical);
            let record = fs::read_to_string(&file).ok().and_then(|text| parse_record(&text, &canonical));
            let want_record = row
                .record_after
                .map(|dir| RegisteredProject { common_dir: dir.map(String::from), ..hand_record(&canonical) });
            let checks = [
                ("outcome", format!("{:?}", got.ok()), format!("{:?}", row.want)),
                ("decide called", called.get().to_string(), row.called.to_string()),
                ("record", format!("{record:?}"), format!("{want_record:?}")),
                ("record file", file.exists().to_string(), row.file_after.to_string()),
                ("layer file", layer_path(&tree, &canonical).exists().to_string(), row.layer_after.to_string()),
            ];
            for (what, got, want) in checks {
                if got != want {
                    failed.push(format!("{}: {what}: expected {want}, got {got}", row.name));
                }
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
