use super::own_layer_open_error::own_layer_open_error;
use ::server_core::projects::ProjectHandle;
use ::source_files::DiskFileSource;
use ::tool_support::project::{
    open_indexed_project_over, open_indexed_project_over_in, open_indexed_project_over_own_layer,
};
use std::path::Path;
use std::sync::Arc;

pub fn open_project_over_chain(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<Arc<dyn ProjectHandle>, String> {
    open_project_over_chain_with_files(Arc::new(DiskFileSource), state_dir, root, folder)
}

pub fn open_project_over_chain_with_files(
    files: Arc<dyn ::shared::FileSource>,
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<Arc<dyn ProjectHandle>, String> {
    match ::builder::open_own_view_with_root_graph(state_dir, root, folder) {
        Some(Ok(own)) => open_indexed_project_over_own_layer(
            root,
            own.view,
            own.root_graph,
            &own.root_graph_file,
            own_layer_files(root, files),
        ),
        Some(Err(err)) => Err(own_layer_open_error(root, &err)),
        None => match folder {
            None => open_indexed_project_over(root, &[]),
            Some(_) => open_indexed_project_over_in(root, &[], folder),
        },
    }
}

fn own_layer_files(root: &Path, files: Arc<dyn ::shared::FileSource>) -> Arc<dyn ::shared::FileSource> {
    let vcs = Arc::new(::repo_state::GitVcs::default());
    let Ok(false) = ::repo_state::has_no_chain(&*vcs, root) else {
        return files;
    };
    let git = vcs.clone();
    let commit_root = root.to_path_buf();
    let commit = Arc::new(
        move |head: Option<&::repo_state::Revision>, read: &mut dyn FnMut(&dyn ::shared::FileSource)| {
            read(&::shared::RevisionFileSource::new(
                &*git,
                &commit_root,
                head,
                Some(::shared::HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
            ));
        },
    );
    Arc::new(::repo_state::OwnedLayerFileSource::new(
        vcs,
        root.to_path_buf(),
        files,
        commit,
    ))
}
