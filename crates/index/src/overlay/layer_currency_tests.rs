// codechi:test zut
use super::layer_currency::layer_currency;
use super::layer_currency_reads::LayerCurrencyReads;
use super::{OverlayCurrency, FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, LayerId, StoreError};

#[derive(Clone, Copy)]
struct Layer {
    mark: Option<&'static str>,
    completion: IndexCompletion,
    commit: Option<&'static str>,
    fold: Option<&'static str>,
    stale: bool,
}

impl LayerCurrencyReads for Layer {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        match key {
            OVERLAY_BUILD_KEY => Ok(self.mark.map(String::from)),
            FOLD_IN_KEY => Ok(self.fold.map(String::from)),
            _ => panic!("unexpected merged key {key}"),
        }
    }

    fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        assert_eq!(key, INDEXED_AT_COMMIT_KEY);
        Ok(self.commit.map(String::from))
    }

    fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        if self.stale {
            return Err(StoreError::StaleLayer {
                layer: LayerId::new("layer"),
                pinned: Some(1),
                base: 2,
            });
        }
        Ok(self.completion)
    }
}

#[test]
fn currency_uses_the_layers_own_completion_and_commit_and_merged_marks() {
    use OverlayCurrency::{Current, Marked, Stale};
    let good = Layer {
        mark: None,
        completion: IndexCompletion::Complete,
        commit: Some("abc"),
        fold: None,
        stale: false,
    };
    for (label, layer, expected) in [
        ("building", Layer { mark: Some("1"), ..good }, Marked),
        ("incomplete", Layer { completion: IndexCompletion::Incomplete, ..good }, Stale),
        ("unrecorded", Layer { completion: IndexCompletion::Unrecorded, ..good }, Stale),
        ("empty commit", Layer { commit: Some(""), ..good }, Stale),
        ("missing commit", Layer { commit: None, ..good }, Stale),
        ("folding", Layer { fold: Some("1"), ..good }, Stale),
        ("stale pin", Layer { stale: true, ..good }, Stale),
        ("current", good, Current),
    ] {
        assert_eq!(layer_currency(&layer).unwrap(), expected, "{label}");
    }
}
