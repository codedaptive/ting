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

#[test]
fn pre_install_buffer_holds_a_buffered_burst_until_install_settles_its_replay() {
    use super::pre_install_replay::PreInstallReplay;
    use std::sync::Arc;

    let rows: [(&str, Vec<PreInstallReplay>, PreInstallReplay); 3] = [
        ("the replay job install queued", vec![PreInstallReplay::Job("job-1".into())], PreInstallReplay::Job("job-1".into())),
        (
            "the first settle stands: a stop after install does not undo it",
            vec![PreInstallReplay::Job("job-1".into()), PreInstallReplay::Lost("stopped".into())],
            PreInstallReplay::Job("job-1".into()),
        ),
        ("an open that stopped before install", vec![PreInstallReplay::Lost("stopped".into())], PreInstallReplay::Lost("stopped".into())),
    ];
    for (name, settles, expected) in rows {
        let buffer = Arc::new(PreInstallBuffer::default());
        assert!(buffer.offer(&changes(&[], &["src/a.rs"], &[], false)), "{name}");
        let waiter = {
            let buffer = buffer.clone();
            std::thread::spawn(move || buffer.wait_settled())
        };
        for settle in settles {
            buffer.settle(settle);
        }
        assert_eq!(waiter.join().unwrap(), expected, "{name}");
        assert!(!buffer.offer(&changes(&[], &["src/late.rs"], &[], false)), "{name}: settled, it syncs itself");
    }
}
