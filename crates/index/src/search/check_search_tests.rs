// codechi:test rit
use super::check_search::check_search;
use super::search_test_support::store_with;
use super::{RecordingSearchSink, SinkCall};

fn rebuilt(sink: &RecordingSearchSink) -> bool {
    sink.calls.iter().any(|call| matches!(call, SinkCall::Rebuild { .. }))
}

mod integration {
    use super::*;

    /// Which stamp a row's sidecar carries when the check opens it.
    #[derive(Clone, Copy)]
    enum Stamp {
        /// `Store::content_revision`.
        Content,
        /// A value the content revision is not, as a stamp an older build left from the store's `revision` can be
        /// (both counters start from the clock, so the test cannot rely on them differing).
        Other,
        /// No stamp kept.
        Unstamped,
    }

    #[test]
    fn rit_a_sidecar_is_kept_only_when_its_stamp_is_the_content_revision() {
        let rows = [
            ("content stamp: kept", Stamp::Content, false),
            ("other stamp: rebuilt", Stamp::Other, true),
            ("no stamp: rebuilt", Stamp::Unstamped, true),
        ];
        let mut failures = Vec::new();
        for (i, (row, stamp, rebuilds)) in rows.into_iter().enumerate() {
            let (_dir, store) = store_with(&format!("check-search-{i}"), &[("a.rs", "pub fn a() {}\n")]);
            let content = store.content_revision().unwrap();
            let stamp = match stamp {
                Stamp::Content => Some(content),
                Stamp::Other => Some(content - 1),
                Stamp::Unstamped => None,
            };
            let mut sink = RecordingSearchSink { stamp, ..RecordingSearchSink::default() };
            assert_eq!(check_search(&store, &mut sink, false), None, "{row}");
            if rebuilt(&sink) != rebuilds {
                failures.push(format!("{row}: expected rebuilt={rebuilds}, calls={:?}", sink.calls));
                continue;
            }
            if !rebuilds {
                assert!(sink.calls.is_empty(), "{row}: {:?}", sink.calls);
                continue;
            }
            assert_eq!(sink.stamp, Some(content), "{row}: stamped with the content revision");
            sink.calls.clear();
            assert_eq!(check_search(&store, &mut sink, false), None, "{row}: the next open");
            assert!(sink.calls.is_empty(), "{row}: rebuilt once, the next open keeps it: {:?}", sink.calls);
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}

#[test]
fn rit_a_new_sidecar_is_rebuilt_whatever_it_answers() {
    let (_dir, store) = store_with("check-search-new", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink::default();
    assert_eq!(check_search(&store, &mut sink, true), None);
    assert!(rebuilt(&sink), "{:?}", sink.calls);
}

#[test]
fn a_stamp_that_cannot_be_read_is_a_warning() {
    let (_dir, store) = store_with("check-search-unread", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = check_search(&store, &mut sink, false).unwrap();
    assert!(warning.starts_with("search sidecar: reading its stamp failed"), "{warning}");
    assert!(sink.calls.is_empty());
}
