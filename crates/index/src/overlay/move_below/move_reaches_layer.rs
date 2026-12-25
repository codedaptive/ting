use super::move_reach::MoveReach;

pub(crate) fn move_reaches_layer(reach: &MoveReach) -> bool {
    if reach.moved.is_empty() {
        return false;
    }
    reach.layer_holds_a_moved_path
        || reach
            .held_key_node_files
            .iter()
            .chain(&reach.override_source_files)
            .any(|file| file.as_ref().is_none_or(|path| reach.moved.contains(path)))
        || reach.moved_references_in_reach
        || !reach.delta_names.is_disjoint(&reach.layer_reference_names)
        || !reach.delta_names.is_disjoint(&reach.reach_names)
        || !reach
            .config_languages_moved
            .is_disjoint(&reach.reference_languages)
}
