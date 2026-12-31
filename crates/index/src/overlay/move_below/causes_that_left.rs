use std::collections::BTreeSet;

use ::store::layer_file::OverrideCause;

pub(crate) fn causes_that_left(
    names_before: &BTreeSet<String>,
    names_after: &BTreeSet<String>,
    configurations_before: &BTreeSet<String>,
    configurations_after: &BTreeSet<String>,
    unpaired_before: &BTreeSet<String>,
    unpaired_after: &BTreeSet<String>,
) -> Vec<OverrideCause> {
    let mut left = Vec::new();
    left.extend(
        names_before
            .difference(names_after)
            .cloned()
            .map(OverrideCause::Name),
    );
    left.extend(
        configurations_before
            .difference(configurations_after)
            .cloned()
            .map(OverrideCause::ModuleConfigurationFile),
    );
    left.extend(
        unpaired_before
            .difference(unpaired_after)
            .cloned()
            .map(OverrideCause::UnpairedNode),
    );
    left
}
