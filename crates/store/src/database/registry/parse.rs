use super::StoreState;
use crate::row::RowError;

impl StoreState {
    pub fn parse(value: &str) -> Result<Self, RowError> {
        match value {
            "preparing" => Ok(Self::Preparing),
            "publishing" => Ok(Self::Publishing),
            "published" => Ok(Self::Published),
            "retiring" => Ok(Self::Retiring),
            _ => Err(RowError::UnknownValue { column: "state", value: value.into() }),
        }
    }
}
