// codechi:test zut
use super::StoreState;
use crate::row::RowError;

const STATES: [(StoreState, &str); 4] = [
    (StoreState::Preparing, "preparing"),
    (StoreState::Publishing, "publishing"),
    (StoreState::Published, "published"),
    (StoreState::Retiring, "retiring"),
];

#[test]
fn as_str() {
    for (state, text) in STATES {
        assert_eq!(state.as_str(), text, "{state:?}");
    }
}

#[test]
fn parse() {
    for (state, text) in STATES {
        assert_eq!(StoreState::parse(text), Ok(state), "{text}");
    }
    for text in ["", "Published", "retired"] {
        assert_eq!(StoreState::parse(text), Err(RowError::UnknownValue {
            column: "state", value: text.into(),
        }));
    }
}
