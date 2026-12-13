//! Older stamps have no content basis. Real postings must survive the first write.
use super::legacy::padded_legacy_sidecar;
use crate::*;
use search_sidecar::search_sidecar_path;

#[test]
fn legacy_stamps_and_postings_survive_migration_without_becoming_content_stamps() {
    for version in [1, 2] {
        let dir = TempDir::new("migration");
        let db = dir.join(DATABASE_FILENAME);
        padded_legacy_sidecar(&search_sidecar_path(&db), version);
        let mut writer = SearchWriter::open(&db).unwrap();
        for migrated in [false, true] {
            if migrated {
                writer.begin().unwrap();
                writer.commit().unwrap();
            }
            let mut reader = SearchReader::open(&db).unwrap().unwrap();
            assert_eq!(reader.store_revision(), (version == 2).then_some(5));
            assert_eq!(writer.stamped_content_revision().unwrap(), None);
            assert_eq!(
                reader.expand_prefix("").unwrap(),
                ["alpha", "alphabet", "beta", "gamma"]
            );
            assert_eq!(
                reader.phrase_matches(&[String::new()], true).unwrap().ids,
                ["n1", "n2", "n3"]
            );
        }
    }
}
