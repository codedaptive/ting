// codechi:test zut
use super::pre_install_buffer::PreInstallBuffer;
use ::watcher::ChangeSet;

fn changes(added: &[&str], changed: &[&str], removed: &[&str], full_rescan: bool) -> ChangeSet {
    let list = |paths: &[&str]| paths.iter().map(|path| path.to_string()).collect();
    ChangeSet { added: list(added), changed: list(changed), removed: list(removed), full_rescan }
}

#[test]
fn pre_install_buffer_delivers_what_the_watcher_saw_before_install_once() {
    type Row = (&'static str, Vec<ChangeSet>, Option<Vec<&'static str>>);
    let rows: [Row; 5] = [
        ("nothing seen: no replay", vec![], None),
        ("an empty burst: no replay", vec![changes(&[], &[], &[], false)], None),
        (
            "an edit after the snapshot, before install: replayed",
            vec![changes(&[], &["src/install.rs"], &[], false)],
            Some(vec!["src/install.rs"]),
        ),
        (
            "bursts merged, sorted, without repeats",
            vec![
                changes(&["src/b.rs"], &["src/a.rs"], &[], false),
                changes(&[], &["src/a.rs"], &["src/c.rs"], false),
            ],
            Some(vec!["src/a.rs", "src/b.rs", "src/c.rs"]),
        ),
        (
            "a full rescan seen: replayed as a full rescan",
            vec![changes(&[], &["src/a.rs"], &[], false), changes(&[], &[], &[], true)],
            Some(vec![]),
        ),
    ];
    for (name, bursts, replay) in rows {
        let buffer = PreInstallBuffer::default();
        for burst in &bursts {
            assert!(buffer.offer(burst), "{name}: taken before install");
        }
        let expected = replay.map(|paths| paths.into_iter().map(String::from).collect::<Vec<String>>());
        assert_eq!(buffer.drain(), expected, "{name}");
        assert!(!buffer.offer(&changes(&[], &["src/late.rs"], &[], false)), "{name}: after install it syncs itself");
        assert_eq!(buffer.drain(), None, "{name}: replayed once");
    }
}
