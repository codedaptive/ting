use crate::identity::OwnGeneration;

pub(super) fn own_text(own: &OwnGeneration) -> String {
    format!("{}/{}#{}", own.folder, own.index_folder, own.generation)
}
