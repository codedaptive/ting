use ::store::layer_file::{EdgeOverride, OverrideCause};
use ::store::{EdgeKey, StoreError};

pub(super) fn drop_or_hide(
    obsolete: &[EdgeKey],
    mut drop_own: impl FnMut(&EdgeKey) -> Result<u64, StoreError>,
) -> Result<Vec<EdgeOverride>, StoreError> {
    let mut overrides = Vec::new();
    for key in obsolete {
        if drop_own(key)? == 0 {
            overrides.push(EdgeOverride {
                hidden: key.clone(),
                causes: [OverrideCause::UnpairedNode(key.target.clone())].into(),
            });
        }
    }
    Ok(overrides)
}
