// codechi:test zit
use crate::database::search::bump_content_revision::bump_content_revision;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::test_store::writer;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::CONTENT_EPOCH_KEY;

#[test]
fn zit_content_epoch_is_created_when_missing_and_kept_on_later_bumps() {
    for (case, legacy) in [("first-content-epoch", false), ("legacy-content-epoch", true)] {
        let (_dir, store) = writer(case);
        let rows = store.rows();
        if legacy {
            upsert_metadata(rows.as_ref(), CONTENT_REVISION_KEY, "41", 1).unwrap();
        }
        assert_eq!(store.metadata(CONTENT_EPOCH_KEY).unwrap(), None, "{case}");
        let first = bump_content_revision(rows.as_ref()).unwrap();
        if legacy {
            assert_eq!(first, 42);
        }
        let epoch = store.metadata(CONTENT_EPOCH_KEY).unwrap().unwrap();
        let suffix = epoch.strip_prefix(&format!("{first}-")).unwrap();
        assert_eq!(suffix.len(), 16, "{case}");
        assert!(suffix.bytes().all(|b| b.is_ascii_hexdigit()), "{case}");
        for offset in 1..=3 {
            assert_eq!(bump_content_revision(rows.as_ref()).unwrap(), first + offset, "{case}");
            assert_eq!(store.metadata(CONTENT_EPOCH_KEY).unwrap().as_ref(), Some(&epoch), "{case}");
        }
    }
}
