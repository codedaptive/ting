// codechi:test zit
use super::astro_framework::AstroFramework;
use crate::frameworks::FrameworkResolver;

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_extract_stamps_its_node_with_the_clock_time() {
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = AstroFramework.extract("src/pages/about.astro", "");
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert_eq!(result.nodes.len(), 1);
        let timestamp = result.nodes[0].updated_at;
        assert!(before <= timestamp && timestamp <= after);
    }
}

// Fork astro.ts:28-29.
#[test]
fn zut_name_is_astro() {
    assert_eq!(AstroFramework.name(), "astro");
}

// Fork astro.ts:28-160.
#[test]
fn zut_languages_are_unrestricted() {
    assert_eq!(AstroFramework.languages(), None);
}
