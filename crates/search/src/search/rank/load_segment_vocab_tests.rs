// codechi:test rit
use std::cell::RefCell;
use std::collections::BTreeMap;
use ::store::{SegmentVocabReads, StoreError};
use super::load_segment_vocab::load_segment_vocab;

struct Fake {
    pairs: Vec<(String, String)>,
    calls: RefCell<Vec<(Option<(String, String)>, usize)>>,
    fail: bool,
}

impl SegmentVocabReads for Fake {
    fn name_segment_vocab_after(&self, after: Option<(&str, &str)>, limit: usize) -> Result<Vec<(String, String)>, StoreError> {
        self.calls.borrow_mut().push((after.map(|(s, n)| (s.into(), n.into())), limit));
        if self.fail {
            return Err(StoreError::Unreadable { path: "vocab".into(), reason: "vocab read failed".into() });
        }
        Ok(self.pairs.iter().filter(|(s, n)| after.is_none_or(|key| (s.as_str(), n.as_str()) > key)).take(limit).cloned().collect())
    }
}

#[test]
fn zut_loads_all_pages_and_advances_after_last_pair() {
    // Fork queries.ts:1174-1233: all reads use the vocabulary.
    let mut pairs: Vec<_> = (0..5_000).map(|i| ("alpha".into(), format!("Name{i:04}"))).collect();
    pairs.push(("beta".into(), "FinalName".into()));
    let fake = Fake { pairs, calls: RefCell::new(Vec::new()), fail: false };
    let result = load_segment_vocab(&fake).unwrap();
    assert_eq!(result.len(), 2);
    assert_eq!(result["alpha"].len(), 5_000);
    assert!(result["alpha"].windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(result["alpha"][0], "Name0000");
    assert_eq!(result["alpha"][4_999], "Name4999");
    assert_eq!(result["beta"], vec!["FinalName"]);
    assert_eq!(*fake.calls.borrow(), vec![(None, 5_000), (Some(("alpha".into(), "Name4999".into())), 5_000), (Some(("beta".into(), "FinalName".into())), 5_000)]);
}

#[test]
fn zut_empty_vocab_loads_as_empty_map() {
    // Fork queries.ts:1174-1233: no vocabulary rows yield no names.
    let fake = Fake { pairs: vec![], calls: RefCell::new(Vec::new()), fail: false };
    assert_eq!(load_segment_vocab(&fake).unwrap(), BTreeMap::new());
    assert_eq!(*fake.calls.borrow(), vec![(None, 5_000)]);
}

#[test]
fn zut_store_error_is_returned_with_its_message() {
    // Fork queries.ts:1174-1233: a failed vocabulary read is not an empty vocabulary.
    let fake = Fake { pairs: vec![], calls: RefCell::new(Vec::new()), fail: true };
    assert!(load_segment_vocab(&fake).unwrap_err().contains("vocab read failed"));
}
