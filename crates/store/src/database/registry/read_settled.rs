use crate::StoreError;

pub(super) fn read_settled<T>(
    tries: usize,
    mut revision: impl FnMut() -> Result<i64, StoreError>,
    mut state: impl FnMut() -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    for _ in 0..tries {
        let before = revision()?;
        let value = state()?;
        if before == revision()? {
            return Ok(value);
        }
    }
    Err(StoreError::RegistryUnsettled { tries })
}
