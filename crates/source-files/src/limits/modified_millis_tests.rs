// codechi:test zit
use std::fs::File;
use std::time::{Duration, UNIX_EPOCH};

use super::modified_millis;
use ::shared::test_support::TempDir;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn whole_milliseconds_since_epoch() {
        let tmp = TempDir::new("modified-millis");
        let file = File::create(tmp.join("mtime")).unwrap();
        for (micros, expected) in [(0, 0), (1_234_567, 1234)] {
            file.set_modified(UNIX_EPOCH + Duration::from_micros(micros)).unwrap();
            assert_eq!(modified_millis(&file.metadata().unwrap()), Some(expected), "{micros}");
        }
    }
}
